// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Adds default lifetimes to (partially-) unannotated IR.

use arc_anyhow::Result;
use database::BindingsGenerator;
use error_report::bail;
use ir::{
    BazelLabel, CcType, CcTypeVariant, FfiRc, FfiString, Func, Item, ItemId, PointerType,
    PointerTypeKind, Record, TreeIR, TypeAlias, IR,
};
use itertools::Itertools;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

macro_rules! fatal_bail {
    ($($arg:tt)*) => {
        return Err(error_report::fatal(error_report::anyhow!($($arg)*)))
    };
}

/// A binding for one (possibly renamed) variable.
pub struct VariableBinding {
    /// A stack of renamings for this variable.
    pub renamed: Vec<Rc<str>>,
}

/// Keeps track of bound variables.
pub struct BindingContext {
    /// Maps user variable names to bindings.
    pub bindings: HashMap<Rc<str>, VariableBinding>,
    /// All variable names we've seen.
    pub names: HashSet<Rc<str>>,
}
fn lifetime_arity(db: &BindingsGenerator, ty: &CcType) -> Result<usize> {
    // TODO(b/454627672): Support other types.
    match ty.variant() {
        CcTypeVariant::Pointer(_) => Ok(1),
        CcTypeVariant::Primitive(_) => Ok(0),
        CcTypeVariant::FuncPointer(_) => {
            bail!("TODO(b/454627672): function pointer returns are unsupported")
        }
        CcTypeVariant::Decl(id) => db.decl_lifetime_arity(*id),
        CcTypeVariant::ConstantArray(arr) => lifetime_arity(db, arr.element_type()),
        CcTypeVariant::Error(msg) => bail!("encountered error type: {:?}", msg),
    }
}

fn has_members_with_lifetimes(db: &BindingsGenerator, rc: &Record) -> bool {
    if rc.has_private_pointer_or_reference_fields() {
        return true;
    }
    for field in rc.fields() {
        if lifetime_arity(db, field.type_()).unwrap_or(0) > 0 {
            return true;
        }
    }
    for base in rc.unambiguous_public_bases() {
        if db.ir().get_decl(base.base_record_id()).is_some()
            && db.decl_lifetime_arity(base.base_record_id()).unwrap_or(0) > 0
        {
            return true;
        }
    }
    false
}

/// If `ty` is an lvalue or rvalue reference, returns it as a pointer type.
fn as_reference(ty: &CcType) -> Option<&PointerType> {
    ty.variant()
        .as_pointer()
        .filter(|pty| matches!(pty.kind(), PointerTypeKind::LValueRef | PointerTypeKind::RValueRef))
}

/// If `ty` is an lvalue or rvalue reference, returns its pointee type; otherwise, returns `ty`.
fn strip_reference(ty: &CcType) -> &CcType {
    as_reference(ty).map_or(ty, PointerType::pointee_type)
}

/// Returns true if `ty` names the record `record_id`.
fn is_record_type(ty: &CcType, record_id: ItemId) -> bool {
    matches!(ty.variant(), CcTypeVariant::Decl(id) if *id == record_id)
}

/// Returns true if the lifetime `name` is written anywhere in `ty`.
fn mentions_lifetime(ty: &CcType, name: &str) -> bool {
    if ty.explicit_lifetimes().iter().any(|l| l.as_str() == name) {
        return true;
    }
    match ty.variant() {
        CcTypeVariant::Pointer(pty) => mentions_lifetime(pty.pointee_type(), name),
        CcTypeVariant::ConstantArray(arr) => mentions_lifetime(arr.element_type(), name),
        CcTypeVariant::Decl(_) => ty.template_args().iter().any(|arg| mentions_lifetime(arg, name)),
        _ => false,
    }
}

/// Returns true if the lifetime `name` is written inside the non-const pointee of a pointer or
/// reference in `ty`, i.e. somewhere a borrow of another argument could be stored.
fn mentions_lifetime_behind_mutable_indirection(ty: &CcType, name: &str) -> bool {
    match ty.variant() {
        CcTypeVariant::Pointer(pty) => {
            let pointee = pty.pointee_type();
            (!pointee.is_const() && mentions_lifetime(pointee, name))
                || mentions_lifetime_behind_mutable_indirection(pointee, name)
        }
        _ => false,
    }
}

/// If `ty` is directly an `absl::optional_ref<T>` specialization (not a type alias), returns its
/// element type (preferring the as-written template argument when present).
fn absl_optional_ref_record_element(db: &BindingsGenerator<'_>, ty: &CcType) -> Option<CcType> {
    let CcTypeVariant::Decl(id) = ty.variant() else {
        return None;
    };
    let Item::Record(record) = db.find_untyped_decl(*id) else {
        return None;
    };
    let ir::TemplateSpecializationKind::AbslOptionalRef(o) =
        record.template_specialization()?.kind()
    else {
        return None;
    };
    match ty.decl_template_args() {
        Some([as_written, ..]) => Some(as_written.clone()),
        _ => Some(o.element_type.clone()),
    }
}

/// If `ty` is a `TypeAlias` (possibly chained) to an `absl::optional_ref<T>`, returns the
/// underlying `absl::optional_ref<T>` `CcType` with reserved names stripped and `ty`'s explicit
/// lifetimes applied (which `CollectExplicitLifetimes` already collects across typedef layers).
fn desugar_absl_optional_ref_alias(db: &BindingsGenerator<'_>, ty: &CcType) -> Option<CcType> {
    let CcTypeVariant::Decl(id) = ty.variant() else {
        return None;
    };
    let Item::TypeAlias(ta) = db.find_untyped_decl(*id) else {
        return None;
    };
    let mut underlying = match desugar_absl_optional_ref_alias(db, ta.underlying_type()) {
        Some(desugared) => desugared,
        None if absl_optional_ref_record_element(db, ta.underlying_type()).is_some() => {
            ta.underlying_type().clone()
        }
        None => return None,
    };
    strip_reserved_from_type(&mut underlying, &mut vec![]);
    let ty_lifetimes = strip_reserved_names(ty.explicit_lifetimes(), &mut vec![]);
    if !ty_lifetimes.is_empty() {
        *underlying.explicit_lifetimes_mut() = ty_lifetimes.into();
    }
    Some(underlying)
}

/// If `ty` is an `absl::optional_ref<T>` (looking through type aliases), returns its element type.
fn absl_optional_ref_element_type(db: &BindingsGenerator<'_>, ty: &CcType) -> Option<CcType> {
    if let Some(elem) = absl_optional_ref_record_element(db, ty) {
        return Some(elem);
    }
    let CcTypeVariant::Decl(id) = ty.variant() else {
        return None;
    };
    match db.find_untyped_decl(*id) {
        Item::TypeAlias(ta) => absl_optional_ref_element_type(db, ta.underlying_type()),
        _ => None,
    }
}

/// Returns true if the lifetime `name` is written in a writable destination of the parameter type
/// `ty`, i.e. where the C++ syntax shows that a borrow of another argument can be stored through
/// it: inside a non-const pointee, inside a non-const `absl::optional_ref`, or inside the template
/// arguments of another by-value record (e.g. `absl::Span<View $a>`, whose elements may be
/// mutable). The latter errs toward acceptance.
fn mentions_lifetime_in_writable_destination(
    db: &BindingsGenerator<'_>,
    ty: &CcType,
    name: &str,
) -> bool {
    if mentions_lifetime_behind_mutable_indirection(ty, name) {
        return true;
    }
    if let Some(elem) = absl_optional_ref_element_type(db, ty) {
        return (!elem.is_const() && mentions_lifetime(&elem, name))
            || mentions_lifetime_behind_mutable_indirection(&elem, name);
    }
    matches!(ty.variant(), CcTypeVariant::Decl(_))
        && ty.template_args().iter().any(|arg| mentions_lifetime(arg, name))
}

/// Built-in lifetime names that do not need to be declared in `$lifetime_params(...)`.
const BUILTIN_LIFETIMES: &[&str] = &["static", "unknown"];

/// The built-in unknown lifetime name (`$unknown` / `$(unknown)` in C++).
const UNKNOWN_LIFETIME: &str = "unknown";

/// Appends every explicit lifetime name written anywhere in `ty` to `out`, in order, without
/// duplicates.
fn collect_lifetimes(ty: &CcType, out: &mut Vec<Rc<str>>) {
    for l in ty.explicit_lifetimes() {
        if !out.iter().any(|o| o.as_ref() == l.as_str()) {
            out.push(Rc::from(l.as_str()));
        }
    }
    match ty.variant() {
        CcTypeVariant::Pointer(pty) => collect_lifetimes(pty.pointee_type(), out),
        CcTypeVariant::ConstantArray(arr) => collect_lifetimes(arr.element_type(), out),
        CcTypeVariant::FuncPointer(fp) => {
            fp.param_and_return_types().iter().for_each(|t| collect_lifetimes(t, out));
        }
        _ => {}
    }
    ty.template_args().iter().for_each(|arg| collect_lifetimes(arg, out));
}

/// Returns true if any type level in the return type of `func` (looking through type aliases)
/// has an explicit `$unknown` lifetime.
pub fn result_has_explicit_unknown_lifetime(db: &BindingsGenerator<'_>, func: &Func) -> bool {
    type_has_explicit_unknown_lifetime(db, func.return_type())
}

/// Returns true if any type level in `ty` (looking through type aliases) has an explicit
/// `$unknown` lifetime.
pub fn type_has_explicit_unknown_lifetime(db: &BindingsGenerator<'_>, ty: &CcType) -> bool {
    if ty.explicit_lifetimes().iter().any(|l| l.as_str() == UNKNOWN_LIFETIME) {
        return true;
    }
    match ty.variant() {
        CcTypeVariant::Pointer(pty) => {
            if type_has_explicit_unknown_lifetime(db, pty.pointee_type()) {
                return true;
            }
        }
        CcTypeVariant::ConstantArray(arr) => {
            if type_has_explicit_unknown_lifetime(db, arr.element_type()) {
                return true;
            }
        }
        CcTypeVariant::FuncPointer(fp) => {
            if fp.param_and_return_types().iter().any(|t| type_has_explicit_unknown_lifetime(db, t))
            {
                return true;
            }
        }
        CcTypeVariant::Decl(id) => {
            if let Item::TypeAlias(ta) = db.find_untyped_decl(*id)
                && type_has_explicit_unknown_lifetime(db, ta.underlying_type())
            {
                return true;
            }
        }
        _ => {}
    }
    ty.template_args().iter().any(|arg| type_has_explicit_unknown_lifetime(db, arg))
}

/// Returns whether a value of type `ty` may carry a borrowed lifetime.
///
/// Function pointers only ever have a `'static` lifetime. Otherwise, if the arity cannot be
/// determined, conservatively assumes the type may carry lifetimes.
fn type_may_carry_lifetime(db: &BindingsGenerator<'_>, ty: &CcType) -> bool {
    match ty.variant() {
        CcTypeVariant::FuncPointer(_) => false,
        _ => lifetime_arity(db, ty).unwrap_or(1) > 0,
    }
}

/// If `ty` is the record `record_id` (or a reference or `absl::optional_ref` to it, including
/// through type aliases to `absl::optional_ref`) without explicit lifetimes, gives it `lifetimes`
/// and returns true.
fn tie_record_type_to_lifetimes(
    db: &BindingsGenerator<'_>,
    ty: &mut CcType,
    record_id: ItemId,
    lifetimes: &[FfiString],
) -> bool {
    let record_type = strip_reference(ty);
    if is_record_type(record_type, record_id) && record_type.explicit_lifetimes().is_empty() {
        let mut record_type = record_type.clone();
        *record_type.explicit_lifetimes_mut() = lifetimes.into();

        match ty.variant_mut() {
            // `ty` is a reference to the record.
            CcTypeVariant::Pointer(pty) => {
                pty.set_pointee_type(record_type);
            }
            _ => *ty = record_type,
        }
        return true;
    }
    if let Some(mut elem) = absl_optional_ref_record_element(db, ty)
        && is_record_type(&elem, record_id)
        && elem.explicit_lifetimes().is_empty()
    {
        *elem.explicit_lifetimes_mut() = lifetimes.into();
        *ty.template_args_mut() = [elem].into();
        return true;
    }
    if let Some(mut desugared) = desugar_absl_optional_ref_alias(db, ty)
        && let Some(mut elem) = absl_optional_ref_record_element(db, &desugared)
        && is_record_type(&elem, record_id)
        && elem.explicit_lifetimes().is_empty()
    {
        *elem.explicit_lifetimes_mut() = lifetimes.into();
        *desugared.template_args_mut() = [elem].into();
        *ty = desugared;
        return true;
    }
    false
}

/// Returns the record `record_id`, if it has a lifetime parameter for its template argument (see
/// `Record::has_template_argument_lifetime`).
fn record_with_template_argument_lifetime(
    db: &BindingsGenerator<'_>,
    record_id: ItemId,
) -> Option<FfiRc<Record>> {
    match db.find_untyped_decl(record_id) {
        Item::Record(record) if record.has_template_argument_lifetime() => Some(record.clone()),
        _ => None,
    }
}

/// In member functions (and friend functions) of a record with a lifetime parameter for its
/// template argument, ties unannotated uses of the record type to that lifetime: in parameters (as
/// in copy and move constructors, assignment operators, and `swap`), and, except for constructors
/// and static member functions, in returned references (as in assignment operators).
///
/// Otherwise, each such use would get its own lifetime, so that (for example) a copy constructor
/// would turn a `Self<'a>` into a `Self<'b>` for arbitrary `'a` and `'b`, and `swap` could
/// exchange the contents of a `Self<'a>` and a `Self<'b>`. A returned `&mut Self` would get the
/// lifetime of the reference to `*this` as its lifetime argument, through which a shorter-lived
/// object could be assigned to `*this`.
///
/// `record_lifetimes` are the lifetimes to use, as named in the IR (before renaming). `is_friend`
/// is whether `func` is a friend function rather than a member function. Returns whether any type
/// was tied.
fn tie_self_types_to_template_argument_lifetime(
    db: &BindingsGenerator<'_>,
    func: &mut Func,
    record_id: ItemId,
    record_lifetimes: &[FfiString],
    is_friend: bool,
) -> bool {
    let mut tied = false;
    let mut is_non_static_member_function = false;
    for param in func.params_mut().iter_mut() {
        if param.identifier() == "__this" {
            is_non_static_member_function = true;
            continue;
        }
        // Note: a `[[clang::lifetimebound]]` parameter of type `const Self&` or
        // `absl::optional_ref<const Self>` only had its outer reference/`optional_ref` lifetime
        // populated by `lower_clang_annotations`, leaving the inner `Self` unannotated. Calling
        // `tie_record_type_to_lifetimes` unconditionally still leaves by-value `Self` parameters
        // already annotated by `lower_clang_annotations` untouched (since `explicit_lifetimes` is
        // non-empty).
        tied |= tie_record_type_to_lifetimes(db, param.type_mut(), record_id, record_lifetimes);
    }
    let is_constructor = *func.cc_name() == ir::UnqualifiedIdentifier::Constructor;
    let tie_return = is_friend || (is_non_static_member_function && !is_constructor);
    if tie_return && as_reference(func.return_type()).is_some() {
        tied |=
            tie_record_type_to_lifetimes(db, func.return_type_mut(), record_id, record_lifetimes);
    }
    tied
}

/// Names that are reserved for attributes Crubit does not implement yet, written like lifetimes
/// (`$solo` is `$(solo)`; see `support/lifetime_annotations.h`). They are not lifetimes.
///
/// A reserved name is ignored as if it were absent, with a warning: it is stripped from every
/// type of a function (parameters, `__this`, result) and of a record (fields) or type alias, and
/// from their declared lifetime parameters (the `lifetime_params` annotation, in any spelling),
/// before lifetimes are bound or arities computed. If every name written on a level is reserved,
/// the level has no explicit lifetime and is elided as usual; it is not treated as unknown. So
/// `int& $a $solo` is `int& $a`, and `int& $solo` is `int&`.
pub const RESERVED_ATTRIBUTES: &[&str] = &["solo"];

/// Returns true if `name` is reserved (see `RESERVED_ATTRIBUTES`).
pub fn is_reserved_lifetime_name(name: &str) -> bool {
    RESERVED_ATTRIBUTES.contains(&name)
}

/// The warning emitted (as a comment above the item) for a reserved name.
pub fn reserved_lifetime_name_warning(name: &str) -> String {
    format!("warning: '${name}' is reserved (no effect yet); ignored")
}

/// Keeps the names in `names` that are not reserved, appending the reserved ones to `found`
/// (without duplicates).
fn strip_reserved_names(names: &[FfiString], found: &mut Vec<Rc<str>>) -> Vec<FfiString> {
    names
        .iter()
        .filter(|name| {
            if !is_reserved_lifetime_name(name.as_str()) {
                return true;
            }
            if !found.iter().any(|f| f.as_ref() == name.as_str()) {
                found.push(Rc::from(name.as_str()));
            }
            false
        })
        .cloned()
        .collect()
}

/// Removes reserved names from every level of `ty`, appending them to `found`.
fn strip_reserved_from_type(ty: &mut CcType, found: &mut Vec<Rc<str>>) {
    if ty.explicit_lifetimes().iter().any(|l| is_reserved_lifetime_name(l.as_str())) {
        let kept = strip_reserved_names(ty.explicit_lifetimes(), found);
        *ty.explicit_lifetimes_mut() = kept.into();
    }
    match ty.variant_mut() {
        CcTypeVariant::Pointer(pty) => {
            let mut pointee = pty.pointee_type().clone();
            strip_reserved_from_type(&mut pointee, found);
            pty.set_pointee_type(pointee);
        }
        CcTypeVariant::ConstantArray(arr) => {
            let mut element = arr.element_type().clone();
            strip_reserved_from_type(&mut element, found);
            arr.set_element_type(element);
        }
        CcTypeVariant::FuncPointer(fp) => {
            let mut types = fp.param_and_return_types().to_vec();
            types.iter_mut().for_each(|t| strip_reserved_from_type(t, found));
            fp.set_param_and_return_types(types.into());
        }
        _ => {}
    }
    for arg in ty.template_args_mut().iter_mut() {
        strip_reserved_from_type(arg, found);
    }
}

/// An item with the reserved names (see `RESERVED_ATTRIBUTES`) removed, and the names removed.
pub struct StrippedOfReserved<T> {
    /// The item without reserved names.
    pub item: T,
    /// The reserved names it had, in order of appearance.
    pub reserved_names: Vec<Rc<str>>,
}

/// Returns a copy of `func` without reserved names (see `RESERVED_ATTRIBUTES`), and the reserved
/// names it had, in order of appearance.
pub fn strip_reserved_from_func(func: &Func) -> StrippedOfReserved<Func> {
    let mut found = vec![];
    let mut new_func = func.clone();
    let kept = strip_reserved_names(func.lifetime_inputs(), &mut found);
    *new_func.lifetime_inputs_mut() = kept.into();
    for param in new_func.params_mut().iter_mut() {
        strip_reserved_from_type(param.type_mut(), &mut found);
    }
    strip_reserved_from_type(new_func.return_type_mut(), &mut found);
    StrippedOfReserved { item: new_func, reserved_names: found }
}

/// Returns a copy of `record` without reserved names in its lifetime parameters and field types,
/// and the reserved names it had. Member functions are stripped when they are transformed.
pub fn strip_reserved_from_record(record: &Record) -> StrippedOfReserved<Record> {
    let mut found = vec![];
    let mut new_record = record.clone();
    let kept = strip_reserved_names(record.lifetime_inputs(), &mut found);
    *new_record.lifetime_inputs_mut() = kept.into();
    for field in new_record.fields_mut().iter_mut() {
        strip_reserved_from_type(field.type_mut(), &mut found);
    }
    let kept_field_lifetimes = strip_reserved_names(record.field_explicit_lifetimes(), &mut found);
    *new_record.field_explicit_lifetimes_mut() = kept_field_lifetimes.into();
    StrippedOfReserved { item: new_record, reserved_names: found }
}

/// Validates that every explicit lifetime annotation on `ty` is syntactically/structurally valid
/// and matches the lifetime arity of the referenced declaration.
fn validate_cc_type_lifetimes(db: &BindingsGenerator<'_>, ty: &CcType) -> Result<()> {
    match ty.variant() {
        CcTypeVariant::Decl(id) => {
            if !ty.explicit_lifetimes().is_empty() {
                let arity = match db.decl_lifetime_arity(*id) {
                    Ok(arity) => arity,
                    Err(err) => {
                        if error_report::is_fatal(&err) {
                            return Err(err);
                        }
                        fatal_bail!(
                            "invalid lifetime annotation on `{}`: {}",
                            db.debug_name(*id),
                            err
                        );
                    }
                };
                if ty.explicit_lifetimes().len() != arity {
                    fatal_bail!(
                        "wrong number of lifetime arguments for `{}`: expected {}, found {}",
                        db.debug_name(*id),
                        arity,
                        ty.explicit_lifetimes().len()
                    );
                }
            }
            for arg in ty.template_args() {
                validate_cc_type_lifetimes(db, arg)?;
            }
            Ok(())
        }
        CcTypeVariant::Pointer(pty) => {
            if ty.explicit_lifetimes().len() > 1 {
                fatal_bail!(
                    "pointers and references may only have one lifetime, found {}: {}",
                    ty.explicit_lifetimes().len(),
                    ty.explicit_lifetimes().iter().map(|l| format!("'{}", l)).join(", ")
                );
            }
            validate_cc_type_lifetimes(db, pty.pointee_type())
        }
        CcTypeVariant::ConstantArray(arr) => {
            if !ty.explicit_lifetimes().is_empty() {
                fatal_bail!(
                    "array types cannot carry lifetime annotations, found: {}",
                    ty.explicit_lifetimes().iter().map(|l| format!("'{}", l)).join(", ")
                );
            }
            validate_cc_type_lifetimes(db, arr.element_type())
        }
        CcTypeVariant::FuncPointer(fp) => {
            if !ty.explicit_lifetimes().is_empty() {
                fatal_bail!(
                    "function pointer types cannot carry lifetime annotations, found: {}",
                    ty.explicit_lifetimes().iter().map(|l| format!("'{}", l)).join(", ")
                );
            }
            for t in fp.param_and_return_types() {
                validate_cc_type_lifetimes(db, t)?;
            }
            Ok(())
        }
        CcTypeVariant::Primitive(_) => {
            if !ty.explicit_lifetimes().is_empty() {
                fatal_bail!(
                    "primitive type `{}` cannot carry lifetime annotations, found: {}",
                    db.cc_type_debug_name(ty),
                    ty.explicit_lifetimes().iter().map(|l| format!("'{}", l)).join(", ")
                );
            }
            Ok(())
        }
        CcTypeVariant::Error(_) => Ok(()),
    }
}

/// Returns explicit non-builtin lifetime names written on fields of `stripped_record` (already
/// stripped of reserved names) that are not declared in `stripped_record.lifetime_inputs()`.
fn collect_undeclared_record_field_lifetimes(stripped_record: &Record) -> Vec<Rc<str>> {
    let declared: HashSet<&str> =
        stripped_record.lifetime_inputs().iter().map(|s| s.as_str()).collect();
    let mut all_field_lifetimes: Vec<Rc<str>> =
        stripped_record.field_explicit_lifetimes().iter().map(|s| Rc::from(s.as_str())).collect();
    // Defensively also check public field `CcType`s in case a synthetic IR record did not populate
    // `field_explicit_lifetimes`.
    for field in stripped_record.fields() {
        collect_lifetimes(field.type_(), &mut all_field_lifetimes);
    }
    let mut undeclared: Vec<Rc<str>> = vec![];
    for name in all_field_lifetimes {
        let s = name.as_ref();
        if BUILTIN_LIFETIMES.contains(&s) || declared.contains(s) {
            continue;
        }
        if !undeclared.iter().any(|u| u.as_ref() == s) {
            undeclared.push(name);
        }
    }
    undeclared
}

/// Collects the synthesized template-argument lifetime names from all ancestor records of a
/// function (walking `enclosing_item_id()` upward without cloning records).
fn collect_ancestor_template_argument_lifetimes<'db>(
    db: &BindingsGenerator<'db>,
    mut enclosing_id: Option<ItemId>,
) -> Vec<&'db str> {
    let mut names = vec![];
    while let Some(id) = enclosing_id {
        let item = db.find_untyped_decl(id);
        if let Item::Record(record) = item
            && record.has_template_argument_lifetime()
            && let Some(lifetime) = record.lifetime_inputs().last()
        {
            names.push(lifetime.as_str());
        }
        enclosing_id = item.enclosing_item_id();
    }
    names
}

/// Validates constructor lifetime annotations on `func` (already stripped of reserved names).
fn validate_constructor_lifetimes(
    db: &BindingsGenerator<'_>,
    func: &Func,
    enclosing_record: Option<&Record>,
    declared_record_lifetimes: &[&str],
    ancestor_template_argument_lifetimes: &[&str],
) -> Result<()> {
    let record_cc_name = enclosing_record.map_or("<record>", |r| r.cc_name().as_str());
    let func_declared_inputs: Vec<&str> =
        func.lifetime_inputs().iter().map(|s| s.as_str()).collect();
    if let Some(this_param) = func.params().first().filter(|p| p.identifier() == "__this") {
        let mut this_lifetimes = vec![];
        collect_lifetimes(this_param.type_(), &mut this_lifetimes);
        for name in this_lifetimes {
            let s = name.as_ref();
            if BUILTIN_LIFETIMES.contains(&s)
                || (ancestor_template_argument_lifetimes.contains(&s)
                    && !func_declared_inputs.contains(&s))
            {
                continue;
            }
            if !declared_record_lifetimes.contains(&s) || func_declared_inputs.contains(&s) {
                fatal_bail!(
                    "constructor of `{}` uses undeclared lifetime `'{}'` on `this`; \
                     add `$lifetime_params(\"{}\")` to `{}`",
                    record_cc_name,
                    s,
                    s,
                    record_cc_name,
                );
            }
        }
    }
    let non_this_params = if func.params().first().is_some_and(|p| p.identifier() == "__this") {
        &func.params()[1..]
    } else {
        func.params()
    };
    let mut per_param_lifetimes: Vec<Vec<Rc<str>>> = Vec::with_capacity(non_this_params.len());
    let mut distinct_param_counts: HashMap<Rc<str>, usize> = HashMap::new();
    for param in non_this_params {
        let mut names = vec![];
        collect_lifetimes(param.type_(), &mut names);
        for name in &names {
            *distinct_param_counts.entry(name.clone()).or_insert(0) += 1;
        }
        per_param_lifetimes.push(names);
    }
    // Writable-destination rule: a lifetime that is not a record lifetime is exempt only if it is
    // shared by at least two parameters and one of them is a writable destination for it, i.e. the
    // C++ syntax shows somewhere a borrow of another argument can be stored: a non-const pointee
    // (`R(View $a& out, const int& $a in)`), or a template argument of a by-value record
    // (`R(absl::Span<View $a> out, const int& $a in)`). Otherwise the annotation does not say
    // whether the record keeps the borrow, and, as for a single parameter, a safe binding would
    // let it (`R(const int& $a x, const int& $a y)` would give a safe
    // `impl<'a> From<(&'a c_int, &'a c_int)> for R`).
    //
    // A generated record carrying the lifetime by value or by const reference
    // (`R(const int& $a x, View $a v)`, `R(const View $a& v, const int& $a in)`) is deliberately
    // not a writable destination here, although every generated record lifetime is invariant and
    // C++ could store through it: that shape most often means that `R` keeps the borrow.
    //
    // Opt-out: a lifetime declared on the constructor itself (`$lifetime_params("a")` on the
    // constructor) states that the record keeps no borrow of it, like Rust's `fn new<'a>`, and is
    // exempt from this rule.
    let has_writable_destination = |name: &Rc<str>| {
        distinct_param_counts.get(name).copied().unwrap_or(0) >= 2
            && non_this_params
                .iter()
                .any(|p| mentions_lifetime_in_writable_destination(db, p.type_(), name))
    };
    for (param, names) in non_this_params.iter().zip(&per_param_lifetimes) {
        for name in names {
            let s = name.as_ref();
            if BUILTIN_LIFETIMES.contains(&s)
                || (ancestor_template_argument_lifetimes.contains(&s)
                    && !func_declared_inputs.contains(&s))
            {
                continue;
            }
            let declared_on_ctor = func_declared_inputs.contains(&s);
            let in_record = declared_record_lifetimes.contains(&s) && !declared_on_ctor;
            if param.clang_lifetimebound() {
                if !in_record {
                    fatal_bail!(
                        "lifetime `'{}'` on [[clang::lifetimebound]] constructor parameter `{}` \
                         of `{}` is not declared in `$lifetime_params(...)` on `{}`",
                        s,
                        param.identifier().as_str(),
                        record_cc_name,
                        record_cc_name,
                    );
                }
            } else if in_record || declared_on_ctor || has_writable_destination(name) {
                continue;
            } else if distinct_param_counts.get(name).copied().unwrap_or(0) >= 2 {
                fatal_bail!(
                    "lifetime `'{}'` is shared by constructor parameters of `{}`, but no parameter \
                     is a writable destination for it (a non-const pointee or a template argument \
                     of a by-value record), so it does not say whether `{}` keeps the borrow; if \
                     `{}` keeps the borrow, add `$lifetime_params(\"{}\")` to `{}`; otherwise \
                     declare `\"{}\"` on the constructor",
                    s,
                    record_cc_name,
                    record_cc_name,
                    record_cc_name,
                    s,
                    record_cc_name,
                    s,
                );
            } else {
                fatal_bail!(
                    "lifetime `'{}'` on constructor parameter `{}` of `{}` does not match any \
                     lifetime parameter of `{}`, so it does not say whether `{}` keeps the \
                     borrow; if `{}` keeps the borrow, add `$lifetime_params(\"{}\")` to `{}`; \
                     otherwise declare `\"{}\"` on the constructor",
                    s,
                    param.identifier().as_str(),
                    record_cc_name,
                    record_cc_name,
                    record_cc_name,
                    record_cc_name,
                    s,
                    record_cc_name,
                    s,
                );
            }
        }
    }
    Ok(())
}

/// Validates function/method lifetime annotations before lowering, given `func` already stripped
/// of reserved names. `enclosing_record` need not be stripped.
fn validate_func_annotations(
    db: &BindingsGenerator<'_>,
    func: &Func,
    enclosing_record: Option<&Record>,
    ancestor_template_argument_lifetimes: &[&str],
) -> Result<()> {
    let func_name = db.debug_name(func.id());
    for param in func.params() {
        validate_cc_type_lifetimes(db, param.type_())?;
    }
    validate_cc_type_lifetimes(db, func.return_type())?;

    let mut used_lifetimes = vec![];
    for param in func.params() {
        collect_lifetimes(param.type_(), &mut used_lifetimes);
    }
    collect_lifetimes(func.return_type(), &mut used_lifetimes);
    for declared in func.lifetime_inputs() {
        if !used_lifetimes.iter().any(|u| u.as_ref() == declared.as_str()) {
            fatal_bail!(
                "declared lifetime `'{}'` in `$lifetime_params(...)` of `{}` is unused",
                declared,
                func_name,
            );
        }
    }

    if *func.cc_name() == ir::UnqualifiedIdentifier::Constructor {
        let declared_record_lifetimes: Vec<&str> = enclosing_record
            .map(|r| unreserved(r.lifetime_inputs()).map(|s| s.as_str()).collect())
            .unwrap_or_default();
        validate_constructor_lifetimes(
            db,
            func,
            enclosing_record,
            &declared_record_lifetimes,
            ancestor_template_argument_lifetimes,
        )?;
    }
    Ok(())
}

/// Validates that every explicit non-builtin lifetime in `func.return_type()` is bound by at
/// least one parameter (including `__this`), by an unshadowed lifetime parameter of the immediate
/// enclosing record of an instance method, or by a synthesized ancestor template-argument lifetime.
/// `enclosing_record` need not be stripped of reserved names.
fn validate_bound_result_lifetimes(
    db: &BindingsGenerator<'_>,
    func: &Func,
    enclosing_record: Option<&Record>,
    func_declared_inputs: &[&str],
    ancestor_template_argument_lifetimes: &[&str],
) -> Result<()> {
    let mut result_lifetimes = vec![];
    collect_lifetimes(func.return_type(), &mut result_lifetimes);
    if result_lifetimes.is_empty() {
        return Ok(());
    }
    let is_constructor = *func.cc_name() == ir::UnqualifiedIdentifier::Constructor;
    let is_instance_method = func.params().first().is_some_and(|p| p.identifier() == "__this");
    let unshadowed_record_lifetimes: Vec<&str> = if is_instance_method && !is_constructor {
        enclosing_record
            .map(|r| {
                unreserved(r.lifetime_inputs())
                    .map(|s| s.as_str())
                    .filter(|name| !func_declared_inputs.contains(name))
                    .collect()
            })
            .unwrap_or_default()
    } else {
        vec![]
    };
    let func_name = db.debug_name(func.id());
    for name in &result_lifetimes {
        let is_unshadowed_builtin = BUILTIN_LIFETIMES.contains(&name.as_ref())
            && !func_declared_inputs.contains(&name.as_ref())
            && !unshadowed_record_lifetimes.contains(&name.as_ref());
        if is_unshadowed_builtin {
            continue;
        }
        let bound_by_param =
            func.params().iter().any(|param| mentions_lifetime(param.type_(), name));
        let bound_by_record = unshadowed_record_lifetimes.contains(&name.as_ref());
        let bound_by_ancestor_template_arg = ancestor_template_argument_lifetimes
            .contains(&name.as_ref())
            && !func_declared_inputs.contains(&name.as_ref());
        if !bound_by_param && !bound_by_record && !bound_by_ancestor_template_arg {
            fatal_bail!(
                "lifetime `'{}'` in return type of `{}` is not bound by any parameter or \
                 enclosing type",
                name,
                func_name
            );
        }
    }
    Ok(())
}

/// Returns a copy of `type_alias` without reserved names, and the reserved names it had.
fn strip_reserved_from_type_alias(type_alias: &TypeAlias) -> (TypeAlias, Vec<Rc<str>>) {
    let mut found = vec![];
    let mut new_type_alias = type_alias.clone();
    let kept = strip_reserved_names(type_alias.lifetime_inputs(), &mut found);
    *new_type_alias.lifetime_inputs_mut() = kept.into();
    strip_reserved_from_type(new_type_alias.underlying_type_mut(), &mut found);
    (new_type_alias, found)
}

/// The declared lifetime parameters of `names` that are not reserved.
fn unreserved(names: &[FfiString]) -> impl Iterator<Item = &FfiString> {
    names.iter().filter(|name| !is_reserved_lifetime_name(name.as_str()))
}

#[cfg_attr(enable_heap_profiling, inline(never))]
pub fn record_lifetime_arity(
    db: &BindingsGenerator,
    rc: &Record,
) -> Result<usize, arc_anyhow::Error> {
    // Do nothing if this record isn't opted into assumed lifetimes.
    let assume_lifetimes = db
        .ir()
        .target_crubit_features(rc.owning_target())
        .contains(crubit_feature::CrubitFeature::AssumeLifetimes);
    if !assume_lifetimes {
        return Ok(0);
    }

    let stripped = strip_reserved_from_record(rc).item;
    let undeclared = collect_undeclared_record_field_lifetimes(&stripped);
    if !undeclared.is_empty() {
        let names = undeclared.iter().map(|l| format!("'{}", l)).join(", ");
        fatal_bail!(
            "field of `{}` uses undeclared lifetime(s) ({}); add `$lifetime_params(...)` to `{}`",
            stripped.cc_name(),
            names,
            stripped.cc_name(),
        );
    }

    // If the record has explicit lifetime inputs set, use those. Reserved names are not
    // lifetimes (see `RESERVED_ATTRIBUTES`).
    let declared = stripped.lifetime_inputs().len();
    if declared > 0 {
        return Ok(declared);
    }

    // TODO(b/498977848): string_view shouldn't be special.
    if rc.is_string_view() {
        return Ok(0);
    }

    if !has_members_with_lifetimes(db, rc) {
        return Ok(0);
    }

    // Otherwise, we need to handle the various ways that a lifetime parameter may be implied.
    for child in rc.children() {
        if let Item::Func(f) = child {
            // There are three cases for [[lifetimebound]] on a member function f. (We're loose
            // here in that "the arity of X" means "the lifetime arity of the type of X".)
            // - If f is a constructor, the arity of a [[lifetimebound]] parameter must match the
            //   arity of *this.
            // - If the implicit parameter of f is marked [[lifetimebound]], then the arity of the
            //   return type must match the arity of *this.
            // - If an arbitrary parameter is marked with [[lifetimebound]], then the arity of the
            //   return type must match the arity of that parameter. For the moment we ignore this
            //   case.
            //
            // We'll pick the first [[lifetimebound]] we can find an arity for. (Even if we
            // chose the type with the highest arity, we wouldn't be able to find a suitable
            // assignment for those parameters later on; users need to annotate their code.)
            if f.params().is_empty() {
                continue;
            }
            let this_param = &f.params()[0];
            if this_param.identifier() != "__this" {
                continue;
            }
            if *f.cc_name() == ir::UnqualifiedIdentifier::Constructor {
                for param in &f.params()[1..] {
                    if param.clang_lifetimebound() {
                        return lifetime_arity(db, param.type_());
                    }
                }
            } else if this_param.clang_lifetimebound() {
                return lifetime_arity(db, f.return_type());
            }
        }
    }
    Ok(0)
}

pub fn decl_lifetime_arity(db: &BindingsGenerator, item_id: ir::ItemId) -> Result<usize> {
    let item = db.find_untyped_decl(item_id);
    match item {
        Item::TypeAlias(ta) if ta.rs_name().as_str() == "raw_string_view" => Ok(1),
        // TODO(b/498977848): We seem to lose the typedef sugar if it's annotated. Note that we
        // explicitly only need to check for StdStringView here (and not the more general
        // rc.is_string_view()).
        Item::Record(rc) => {
            if let Some(ts) = &rc.template_specialization()
                && matches!(
                    ts.kind(),
                    ir::TemplateSpecializationKind::StdStringView
                        | ir::TemplateSpecializationKind::AbslSpan(_)
                        | ir::TemplateSpecializationKind::AbslOptionalRef(_)
                        | ir::TemplateSpecializationKind::C9Co(_)
                )
            {
                Ok(1)
            } else {
                record_lifetime_arity(db, rc)
            }
        }
        Item::TypeAlias(ta) => {
            // Here and elsewhere in this function: change has_bindings.rs to check for additional
            // Item kinds when they are supported.
            // TODO(b/517949862): This needs to change once we add lifetime binders to type aliases.
            lifetime_arity(db, ta.underlying_type())
        }
        Item::IncompleteRecord(_) => {
            bail!("Incomplete records unhandled for lifetimes: {:?}", item.cc_name_as_str())
        }
        Item::Enum(_ec) => bail!("Enums unhandled for lifetimes: {:?}", item.cc_name_as_str()),
        Item::ExistingRustType(existing_rust_type) => {
            Ok(existing_rust_type.lifetime_inputs().len())
        }
        Item::Func(_) => {
            bail!("Unexpected function found in type position: {:?}", item.cc_name_as_str())
        }
        Item::Comment(_) => {
            bail!("Unexpected comment found in type position: {:?}", item.cc_name_as_str())
        }
        Item::Namespace(_) => {
            bail!("Unexpected namespace found in type position: {:?}", item.cc_name_as_str())
        }
        Item::UseMod(_) => {
            bail!("Unexpected UseMod found in type position: {:?}", item.cc_name_as_str())
        }
        Item::GlobalVar(_) => {
            bail!("Unexpected global var found in type position: {:?}", item.cc_name_as_str())
        }
        Item::Constant(_) => {
            bail!("Unexpected const found in type position: {:?}", item.cc_name_as_str())
        }
        Item::UnsupportedItem(_) => {
            bail!("Unexpected unsupported item found in type position: {:?}", item.cc_name_as_str())
        }
    }
}

/// Manages bindings for lifetime names. We expect to start with a `new` `BindingContext` for each
/// item I being imported. This `BindingContext` should contain bindings for all parent items of I.
/// The `BindingContext` will rename bindings that are shadowed and will never use the same renaming
/// twice.
impl BindingContext {
    /// Binds the variable `id`, returning a unique name for it.
    pub fn push_new_binding(&mut self, id: &Rc<str>) -> Rc<str> {
        let mut binding =
            self.bindings.remove(id).unwrap_or_else(|| VariableBinding { renamed: vec![] });
        let fresh_name = self.fresh_name_for(id);
        binding.renamed.push(fresh_name.clone());
        self.bindings.insert(id.clone(), binding);
        self.names.insert(fresh_name.clone());
        fresh_name
    }

    /// Returns a fresh variable name.
    pub fn push_fresh_binding(&mut self, hint: Option<&Rc<str>>) -> Rc<str> {
        let fresh_name = match hint {
            Some(id) => self.fresh_name_for(id),
            None => self.fresh_name_for(&Rc::from("lt")),
        };
        self.push_new_binding(&fresh_name)
    }

    /// If `id` is already bound, returns its renaming; otherwise, creates a new binding for it,
    /// and calls the provided function with the renaming.
    pub fn get_or_push_new_binding<F: FnOnce(&Rc<str>)>(&mut self, id: &Rc<str>, f: F) -> Rc<str> {
        if let Some(binding) = self.bindings.get(id) {
            return binding.renamed.last().unwrap().clone();
        }
        let new_binding = self.push_new_binding(id);
        f(&new_binding);
        new_binding
    }

    /// Returns a fresh variable name based on `id`.
    pub fn fresh_name_for(&self, id: &Rc<str>) -> Rc<str> {
        if !self.names.contains(id) {
            return id.clone();
        }
        let mut ix = 0;
        loop {
            let name = format!("{}_{}", id, ix);
            if !self.names.contains(name.as_str()) {
                return Rc::from(name);
            }
            ix += 1;
        }
    }

    /// Removes the last binding for `id`.
    pub fn pop_binding(&mut self, id: &Rc<str>) {
        let mut last_binding = self.bindings.remove(id).unwrap();
        last_binding.renamed.pop();
        if !last_binding.renamed.is_empty() {
            self.bindings.insert(id.clone(), last_binding);
        }
    }

    /// Creates a binding context with builtin lifetimes configured.
    pub fn new() -> Self {
        let mut ctx = BindingContext { bindings: HashMap::new(), names: HashSet::new() };
        ctx.push_new_binding(&Rc::from("static"));
        ctx.push_new_binding(&Rc::from("unknown"));
        ctx
    }
}

impl Default for BindingContext {
    fn default() -> Self {
        BindingContext::new()
    }
}

struct LifetimeDefaults<'a, 'db> {
    db: &'a BindingsGenerator<'db>,
    bindings: BindingContext,
}

/// Used to keep track of the state we're in when ascribing lifetimes.
#[derive(Clone, Debug, PartialEq)]
enum LifetimeState {
    /// No lifetimes have been seen.
    Unseen,
    /// A single lifetime has been seen.
    Single(Rc<str>),
    /// We can't ascribe a lifetime.
    Unknown,
}

impl LifetimeState {
    fn update(&mut self, next: &LifetimeState) {
        match (&self, next) {
            (LifetimeState::Unseen, n) => *self = n.clone(),
            (_, LifetimeState::Unseen) => (),
            (LifetimeState::Single(a), LifetimeState::Single(b)) if a == b => (),
            _ => *self = LifetimeState::Unknown,
        }
    }
}

/// The result of adding lifetimes to a type.
struct LifetimeResult {
    /// The rewritten type.
    ty: CcType,
    /// Output state for default lifetime assignment.
    state: LifetimeState,
    /// Output state for default lifetime assignment on `this`.
    this_state: LifetimeState,
}

impl<'a, 'db> LifetimeDefaults<'a, 'db> {
    fn new(db: &'a BindingsGenerator<'db>) -> Self {
        LifetimeDefaults { db, bindings: BindingContext::new() }
    }

    /// Returns a state representing the given `lifetime`.
    fn get_state_for_annotated_lifetime(
        &mut self,
        lifetime: &[FfiString],
        new_bindings: &mut Vec<Rc<str>>,
    ) -> LifetimeState {
        match lifetime {
            [] => LifetimeState::Unseen,
            [id] => {
                let id_rc = Rc::from(id.as_str());
                let binding = self
                    .bindings
                    .get_or_push_new_binding(&id_rc, |name| new_bindings.push(name.clone()));
                if binding.as_ref() == "unknown" {
                    LifetimeState::Unknown
                } else {
                    LifetimeState::Single(binding)
                }
            }
            // TODO(b/454627672): multiple variables.
            _ => LifetimeState::Unknown,
        }
    }

    /// Returns a lifetime (suitable for use as an annotation) from `state` if `state`
    /// unambiguously refers to a lifetime.
    fn get_lifetime_for_state(&mut self, state: &LifetimeState) -> Vec<Rc<str>> {
        match state {
            LifetimeState::Single(lifetime) => vec![lifetime.clone()],
            _ => vec![],
        }
    }

    fn decl_lifetime_arity_nonzero(&self, id: &ItemId) -> Option<usize> {
        self.db.decl_lifetime_arity(*id).ok().filter(|&arity| arity > 0)
    }

    fn resolves_to_unknown(&self, name: &str) -> bool {
        self.bindings
            .bindings
            .get(name)
            .and_then(|b| b.renamed.last())
            .is_some_and(|renamed| renamed.as_ref() == UNKNOWN_LIFETIME)
    }

    fn bind_explicit_lifetimes(
        &mut self,
        lifetimes: &[FfiString],
        new_bindings: &mut Vec<Rc<str>>,
    ) -> (Vec<Rc<str>>, LifetimeState) {
        if lifetimes.is_empty() {
            return (vec![], LifetimeState::Unseen);
        }
        let renamed: Vec<Rc<str>> = lifetimes
            .iter()
            .map(|id| {
                let id_rc = Rc::from(id.as_str());
                self.bindings
                    .get_or_push_new_binding(&id_rc, |name| new_bindings.push(name.clone()))
            })
            .collect();
        if renamed.iter().any(|l| l.as_ref() == "unknown") {
            return (vec![], LifetimeState::Unknown);
        }
        let state = if let Some(first) = renamed.first()
            && renamed.iter().all(|l| l == first)
        {
            LifetimeState::Single(first.clone())
        } else {
            LifetimeState::Unknown
        };
        (renamed, state)
    }

    /// Adds lifetimes to a type in input position. Returns the new type paired with a LifetimeState
    /// describing the lifetimes we encountered and a list of any lifetimes we had to bind.
    /// `name_hint` is used to name the lifetime parameter when we need to make one.
    /// `is_this` must be `true` if this type is being used for the C++ implicit `this`.
    fn add_lifetime_to_input_type(
        &mut self,
        is_this: bool,
        name_hint: Option<&Rc<str>>,
        new_bindings: &mut Vec<Rc<str>>,
        ty: &CcType,
        this_lifetimebound_names: Option<&[Rc<str>]>,
    ) -> Result<LifetimeResult> {
        if let Some(desugared) = desugar_absl_optional_ref_alias(self.db, ty) {
            return self.add_lifetime_to_input_type(
                is_this,
                name_hint,
                new_bindings,
                &desugared,
                this_lifetimebound_names,
            );
        }
        match ty.variant() {
            CcTypeVariant::Decl(id) if self.decl_lifetime_arity_nonzero(id).is_some() => {
                let arity = self.decl_lifetime_arity_nonzero(id).unwrap();
                let mut new_ty = ty.clone();
                if let Some(type_arg) = self.type_arg_for_use(*id, ty.decl_template_args()) {
                    let LifetimeResult { ty: type_arg, .. } = self.add_lifetime_to_input_type(
                        false,
                        name_hint,
                        new_bindings,
                        &type_arg,
                        None,
                    )?;
                    *new_ty.template_args_mut() = [type_arg].into();
                } else {
                    self.lower_unknown_in_template_args(&mut new_ty, new_bindings)?;
                }
                let (explicit_lifetimes, state) = if !ty.explicit_lifetimes().is_empty() {
                    if ty.explicit_lifetimes().len() == arity {
                        self.bind_explicit_lifetimes(ty.explicit_lifetimes(), new_bindings)
                    } else {
                        fatal_bail!(
                            "wrong number of lifetime arguments for `{}`: expected {}, found {}",
                            self.db.debug_name(*id),
                            arity,
                            ty.explicit_lifetimes().len()
                        );
                    }
                } else {
                    match this_lifetimebound_names {
                        Some(this_bound) if !this_bound.is_empty() && this_bound.len() == arity => {
                            let state = if this_bound.len() == 1 {
                                LifetimeState::Single(this_bound[0].clone())
                            } else {
                                LifetimeState::Unknown
                            };
                            (this_bound.to_vec(), state)
                        }
                        _ => {
                            let mut fresh = Vec::with_capacity(arity);
                            for _ in 0..arity {
                                let lifetime = self.bindings.push_fresh_binding(name_hint);
                                new_bindings.push(lifetime.clone());
                                fresh.push(lifetime);
                            }
                            let state = if fresh.len() == 1 {
                                LifetimeState::Single(fresh[0].clone())
                            } else {
                                LifetimeState::Unknown
                            };
                            (fresh, state)
                        }
                    }
                };
                *new_ty.explicit_lifetimes_mut() = explicit_lifetimes.into_iter().collect();

                Ok(LifetimeResult { ty: new_ty, state, this_state: LifetimeState::Unseen })
            }
            CcTypeVariant::Pointer(pty) if is_this || pty.kind() == PointerTypeKind::LValueRef => {
                let LifetimeResult { ty: pointee_type, .. } = self.add_lifetime_to_input_type(
                    false,
                    name_hint,
                    new_bindings,
                    pty.pointee_type(),
                    this_lifetimebound_names,
                )?;
                let mut state =
                    self.get_state_for_annotated_lifetime(ty.explicit_lifetimes(), new_bindings);
                if state == LifetimeState::Unseen {
                    let lifetime = self.bindings.push_fresh_binding(name_hint);
                    new_bindings.push(lifetime.clone());
                    state = LifetimeState::Single(lifetime);
                }
                let mut new_ty = ty.clone();
                let kind = if state == LifetimeState::Unknown && !is_this {
                    PointerTypeKind::NonNull
                } else {
                    pty.kind()
                };
                *new_ty.variant_mut() = CcTypeVariant::Pointer(PointerType::new(
                    kind,
                    pty.lifetime(),
                    FfiRc::new(pointee_type),
                ));
                *new_ty.explicit_lifetimes_mut() =
                    self.get_lifetime_for_state(&state).into_iter().collect();

                if is_this {
                    Ok(LifetimeResult {
                        ty: new_ty,
                        state: LifetimeState::Unseen,
                        this_state: state,
                    })
                } else {
                    Ok(LifetimeResult { ty: new_ty, state, this_state: LifetimeState::Unseen })
                }
            }
            CcTypeVariant::Decl(_) => {
                let mut new_ty = ty.clone();
                self.lower_unknown_in_template_args(&mut new_ty, new_bindings)?;
                Ok(LifetimeResult {
                    ty: new_ty,
                    state: LifetimeState::Unseen,
                    this_state: LifetimeState::Unseen,
                })
            }
            // A raw pointer keeps its own lifetimes; only `$unknown`s in the template arguments of
            // the record it points to (through any number of pointers) are lowered.
            CcTypeVariant::Pointer(pty)
                if mentions_lifetime(pty.pointee_type(), UNKNOWN_LIFETIME) =>
            {
                Ok(LifetimeResult {
                    ty: self.lower_unknown_in_raw_pointee(ty, new_bindings)?,
                    state: LifetimeState::Unseen,
                    this_state: LifetimeState::Unseen,
                })
            }
            _ => Ok(LifetimeResult {
                ty: ty.clone(),
                state: LifetimeState::Unseen,
                this_state: LifetimeState::Unseen,
            }),
        }
    }

    /// Returns whether a function returning `ty` is subject to `[[clang::coro_lifetimebound]]`:
    /// clang then treats all of its parameters, including the implicit object parameter, as
    /// `[[clang::lifetimebound]]` (`CheckCoroCall` in clang's `CheckExprLifetime.cpp`).
    ///
    /// The only coroutine return type Crubit binds is `c9::Co`, which is declared
    /// `[[clang::coro_return_type]] [[clang::coro_lifetimebound]]`. The importer does not record
    /// `[[clang::coro_disable_lifetimebound]]` on the function; ignoring it is conservative, since
    /// it only ties the result to more inputs than the function needs.
    fn is_coro_lifetimebound(&self, ty: &CcType) -> bool {
        let CcTypeVariant::Decl(id) = ty.variant() else {
            return false;
        };
        let Item::Record(record) = self.db.find_untyped_decl(*id) else {
            return false;
        };
        matches!(
            record.template_specialization().map(|ts| ts.kind()),
            Some(ir::TemplateSpecializationKind::C9Co(_))
        )
    }

    /// Returns the (raw) type argument applied to the decl `id`.
    fn type_arg_from_decl_id(&mut self, id: ItemId) -> Option<CcType> {
        match self.db.find_untyped_decl(id) {
            Item::Record(record) => {
                let ts = record.template_specialization()?;
                match ts.kind() {
                    ir::TemplateSpecializationKind::StdVector(v) => Some(v.element_type.clone()),
                    ir::TemplateSpecializationKind::StdUniquePtr(p) => Some(p.element_type.clone()),
                    ir::TemplateSpecializationKind::C9Co(c) => Some(c.element_type.clone()),
                    ir::TemplateSpecializationKind::AbslSpan(s) => Some(s.element_type.clone()),
                    ir::TemplateSpecializationKind::AbslOptionalRef(o) => {
                        Some(o.element_type.clone())
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Returns the type argument to rewrite for one use of the decl `id`, whose as-written
    /// template arguments (if the importer recorded any) are `template_args`.
    ///
    /// Returns `None` if `id` is not a specialization whose type argument this transform rewrites
    /// (see `type_arg_from_decl_id`). Otherwise prefers the argument as written at the use site,
    /// because the decl is shared by every use with the same canonical arguments: its argument has
    /// lost any lifetime written on the argument, as in `absl::Span<View $a>`.
    fn type_arg_for_use(&mut self, id: ItemId, template_args: Option<&[CcType]>) -> Option<CcType> {
        let decl_arg = self.type_arg_from_decl_id(id)?;
        match template_args {
            // The rewritten specializations take their element type first.
            Some([as_written, ..]) => Some(as_written.clone()),
            _ => Some(decl_arg),
        }
    }

    /// Returns `ty` with `lower_unknown_in_template_args` applied to the record it points to,
    /// through any number of pointer levels. The pointer levels themselves are kept as written.
    fn lower_unknown_in_raw_pointee(
        &mut self,
        ty: &CcType,
        new_bindings: &mut Vec<Rc<str>>,
    ) -> Result<CcType> {
        let mut new_ty = ty.clone();
        match ty.variant() {
            CcTypeVariant::Pointer(pty) => {
                let pointee_type =
                    self.lower_unknown_in_raw_pointee(pty.pointee_type(), new_bindings)?;
                *new_ty.variant_mut() = CcTypeVariant::Pointer(PointerType::new(
                    pty.kind(),
                    pty.lifetime(),
                    FfiRc::new(pointee_type),
                ));
            }
            CcTypeVariant::Decl(_) => {
                self.lower_unknown_in_template_args(&mut new_ty, new_bindings)?
            }
            _ => {}
        }
        Ok(new_ty)
    }

    /// Lowers explicit `$unknown` lifetimes in the as-written template arguments of `ty`, which
    /// `type_arg_for_use` does not rewrite (as for `std::optional` and `std::pair`), the way
    /// `add_lifetime_to_output_type` lowers them in a result: record lifetimes are cleared
    /// (producing `'static`) and references become non-null raw pointers.
    ///
    /// Bridges and uniform-repr templates read these arguments as written, so an `$unknown` left
    /// in them would be emitted as an undeclared `'unknown` lifetime. Arguments that do not
    /// mention `$unknown` are kept as they are.
    fn lower_unknown_in_template_args(
        &mut self,
        ty: &mut CcType,
        new_bindings: &mut Vec<Rc<str>>,
    ) -> Result<()> {
        if !ty.template_args().iter().any(|arg| mentions_lifetime(arg, UNKNOWN_LIFETIME)) {
            return Ok(());
        }
        let args = ty
            .template_args()
            .iter()
            .map(|arg| {
                if mentions_lifetime(arg, UNKNOWN_LIFETIME) {
                    self.add_lifetime_to_output_type(&vec![], false, new_bindings, arg)
                } else {
                    Ok(arg.clone())
                }
            })
            .collect::<Result<Vec<_>>>()?;
        *ty.template_args_mut() = args.into_iter().collect();
        Ok(())
    }

    /// Adds lifetimes to a type in output position. `lifetime_hint` is used to assign a lifetime
    /// when one is not otherwise available. If `lifetime_hint` is empty, no new lifetimes will be
    /// assigned.
    fn add_lifetime_to_output_type(
        &mut self,
        lifetime_hint: &Vec<Rc<str>>,
        generate_fresh_if_empty: bool,
        new_bindings: &mut Vec<Rc<str>>,
        ty: &CcType,
    ) -> Result<CcType> {
        match ty.variant() {
            CcTypeVariant::Decl(id) => {
                let mut new_ty = ty.clone();
                if let Some(arity) = self.decl_lifetime_arity_nonzero(id) {
                    // If there's a previously-annotated lifetime, use that.
                    if !ty.explicit_lifetimes().is_empty() {
                        if ty.explicit_lifetimes().len() == arity {
                            let (explicit_lifetimes, _) =
                                self.bind_explicit_lifetimes(ty.explicit_lifetimes(), new_bindings);
                            *new_ty.explicit_lifetimes_mut() =
                                explicit_lifetimes.into_iter().collect();
                        } else {
                            fatal_bail!(
                                "wrong number of lifetime arguments for `{}`: expected {}, found {}",
                                self.db.debug_name(*id),
                                arity,
                                ty.explicit_lifetimes().len()
                            );
                        }
                    } else if lifetime_hint.len() == arity {
                        *new_ty.explicit_lifetimes_mut() = lifetime_hint.iter().cloned().collect();
                    } else if let [lifetime] = lifetime_hint.as_slice() {
                        // As in Rust's lifetime elision, a result type that takes several
                        // lifetimes gets the single input lifetime for all of them.
                        *new_ty.explicit_lifetimes_mut() =
                            std::iter::repeat_n(lifetime.clone(), arity).collect();
                    } else if generate_fresh_if_empty {
                        let mut fresh = Vec::with_capacity(arity);
                        for _ in 0..arity {
                            let lifetime = self.bindings.push_fresh_binding(None);
                            new_bindings.push(lifetime.clone());
                            fresh.push(FfiString::from(lifetime));
                        }
                        *new_ty.explicit_lifetimes_mut() = fresh.into();
                    }
                }
                if let Some(elt) = self.type_arg_for_use(*id, ty.decl_template_args()) {
                    let elt_lowered = self.add_lifetime_to_output_type(
                        lifetime_hint,
                        generate_fresh_if_empty,
                        new_bindings,
                        &elt,
                    )?;
                    *new_ty.template_args_mut() = [elt_lowered].into();
                } else {
                    self.lower_unknown_in_template_args(&mut new_ty, new_bindings)?;
                }
                Ok(new_ty)
            }
            CcTypeVariant::Pointer(pty)
                if matches!(
                    pty.kind(),
                    PointerTypeKind::LValueRef | PointerTypeKind::RValueRef
                ) && ty
                    .explicit_lifetimes()
                    .iter()
                    .any(|l| self.resolves_to_unknown(l.as_str())) =>
            {
                // A reference whose lifetime is explicitly `$unknown` cannot be a Rust reference:
                // the caller could pick any lifetime for it. Bind it conservatively as a non-null
                // raw pointer.
                let mut new_ty = ty.clone();
                let pointee_type = self.add_lifetime_to_output_type(
                    &vec![],
                    false,
                    new_bindings,
                    pty.pointee_type(),
                )?;
                *new_ty.variant_mut() = CcTypeVariant::Pointer(PointerType::new(
                    PointerTypeKind::NonNull,
                    pty.lifetime(),
                    FfiRc::new(pointee_type),
                ));
                new_ty.explicit_lifetimes_mut().clear();
                Ok(new_ty)
            }
            CcTypeVariant::Pointer(pty) if pty.kind() == PointerTypeKind::LValueRef => {
                let mut new_ty = ty.clone();
                // If there's a previously-annotated lifetime, use that.
                if !ty.explicit_lifetimes().is_empty() {
                    let (explicit_lifetimes, _) =
                        self.bind_explicit_lifetimes(ty.explicit_lifetimes(), new_bindings);
                    *new_ty.explicit_lifetimes_mut() = explicit_lifetimes.into_iter().collect();
                    let pointee_type = self.add_lifetime_to_output_type(
                        &vec![],
                        false,
                        new_bindings,
                        pty.pointee_type(),
                    )?;
                    *new_ty.variant_mut() = CcTypeVariant::Pointer(PointerType::new(
                        pty.kind(),
                        pty.lifetime(),
                        FfiRc::new(pointee_type),
                    ));
                    return Ok(new_ty);
                }
                // If there is no viable inferred lifetime, we need to downgrade this to a raw
                // pointer. We can at least mark it non-null. (An argument could be made about
                // doing this later on provided we have a fuller treatement of safe/unsafe types
                // selected by the presence of lifetime inputs.)
                let kind =
                    if lifetime_hint.is_empty() { PointerTypeKind::NonNull } else { pty.kind() };
                let pointee_type = self.add_lifetime_to_output_type(
                    lifetime_hint,
                    generate_fresh_if_empty,
                    new_bindings,
                    pty.pointee_type(),
                )?;
                *new_ty.variant_mut() = CcTypeVariant::Pointer(PointerType::new(
                    kind,
                    pty.lifetime(),
                    FfiRc::new(pointee_type),
                ));
                *new_ty.explicit_lifetimes_mut() = lifetime_hint.iter().cloned().collect();

                Ok(new_ty)
            }
            CcTypeVariant::Pointer(pty)
                if mentions_lifetime(pty.pointee_type(), UNKNOWN_LIFETIME)
                    || ty
                        .explicit_lifetimes()
                        .iter()
                        .any(|l| self.resolves_to_unknown(l.as_str())) =>
            {
                let mut new_ty = ty.clone();
                if ty.explicit_lifetimes().iter().any(|l| self.resolves_to_unknown(l.as_str())) {
                    new_ty.explicit_lifetimes_mut().clear();
                }
                let pointee_type = self.add_lifetime_to_output_type(
                    &vec![],
                    false,
                    new_bindings,
                    pty.pointee_type(),
                )?;
                *new_ty.variant_mut() = CcTypeVariant::Pointer(PointerType::new(
                    pty.kind(),
                    pty.lifetime(),
                    FfiRc::new(pointee_type),
                ));
                Ok(new_ty)
            }
            _ => Ok(ty.clone()),
        }
    }

    /// Returns the number of lifetime parameters `ty` expects to take, where `ty` may be a type
    /// that has not yet been transformed.
    fn get_lifetime_arity(&mut self, ty: &CcType) -> Result<usize> {
        lifetime_arity(self.db, ty)
    }

    fn inject_lifetimes_into_this(
        &mut self,
        param: &mut ir::FuncParam,
        lifetimes: &[FfiString],
    ) -> Result<()> {
        let CcTypeVariant::Pointer(pty) = param.type_mut().variant_mut() else {
            bail!("the implicit `this` parameter did not have pointer type");
        };
        if !pty.pointee_type().explicit_lifetimes().is_empty()
            && pty.pointee_type().explicit_lifetimes() != lifetimes
        {
            fatal_bail!("lifetime mismatch on implicit `this`: provided in code: {:#?} vs expected by inference: {:#?}", pty.pointee_type().explicit_lifetimes(), lifetimes);
        }
        let mut pointee_type = pty.pointee_type().clone();
        *pointee_type.explicit_lifetimes_mut() = lifetimes.into();
        pty.set_pointee_type(pointee_type);

        Ok(())
    }

    /// Transforms a function with Clang lifetime annotations into a function with Crubit-style
    /// lifetime annotations. `this_lifetimebound_names` is a slice of all lifetimes that are
    /// applied to `*this`. (If `func` is not a member function, then `this_lifetimebound_names`
    /// should be empty.) This function will not rename any existing lifetimes.
    fn lower_clang_annotations(
        &mut self,
        func: &mut Func,
        this_lifetimebound_names: &[Rc<str>],
    ) -> Result<()> {
        // TODO(b/475407556): Support lifetime_capture_by.
        let mut return_lifetime: Vec<FfiString> = func.return_type().explicit_lifetimes().to_vec();
        let return_had_explicit_lifetimes = !return_lifetime.is_empty();
        let mut lifetime_from_user = return_had_explicit_lifetimes;
        let mut has_lifetimebound = false;
        let is_constructor = *func.cc_name() == ir::UnqualifiedIdentifier::Constructor;
        // `c9::Co` is `[[clang::coro_lifetimebound]]`: every parameter of a function returning it
        // that can carry a lifetime, including the implicit object parameter, is lifetimebound.
        let coro_lifetimebound = !is_constructor && self.is_coro_lifetimebound(func.return_type());
        let lifetimebound: Vec<bool> = func
            .params()
            .iter()
            .map(|param| {
                param.clang_lifetimebound()
                    || (coro_lifetimebound
                        && lifetime_arity(self.db, param.type_()).unwrap_or(1) > 0)
            })
            .collect();
        // First, check to see if there are any existing lifetime annotations that we need to
        // respect.
        for (ix, param) in func.params().iter().enumerate() {
            if lifetimebound[ix] || (is_constructor && ix == 0) {
                has_lifetimebound |= lifetimebound[ix];
                if return_lifetime.is_empty() {
                    // If a [[lifetimebound]] parameter already has a lifetime annotation and we
                    // don't have a lifetime for the return value yet, use the parameter's
                    // annotation.
                    if !param.type_().explicit_lifetimes().is_empty() {
                        return_lifetime = param.type_().explicit_lifetimes().to_vec();
                        lifetime_from_user = true;
                    }
                } else if !param.type_().explicit_lifetimes().is_empty()
                    && param.type_().explicit_lifetimes() != return_lifetime.as_slice()
                {
                    // If there's a conflict between what we believe is the [[lifetimebound]]
                    // lifetime and the one annotated on a parameter, return a fatal diagnostic.
                    fatal_bail!(
                        "lifetimebound: lifetime mismatch in function {:#?} between parameter {:#?} with lifetime {:#?} and return with lifetime {:#?}",
                        func.cc_name(),
                        param.identifier().as_str(),
                        param.type_().explicit_lifetimes(),
                        &return_lifetime
                    );
                }
            }
        }
        if !has_lifetimebound {
            // If there are no [[lifetimebound]] parameters, we don't need to change anything.
            return Ok(());
        }
        // We have at least one parameter because `has_lifetimebound`.
        let is_member_function = func.params()[0].identifier() == "__this";
        if return_lifetime.is_empty() {
            // We still don't have any explicit annotations.
            // Below, `L(v)` returns the ordered list of lifetimes for the type of value `v`.
            // `L(x) : L(y)` indicates that the lifetimes of value `x` pairwise outlast the
            // lifetimes of value `y`. Since we don't currently keep track of constraints, we
            // effectively require `L(x) = L(y)`.
            if is_constructor {
                // Forall lifetimebound parameters P, L(P) : L(*this).
                return_lifetime =
                    this_lifetimebound_names.iter().cloned().map(FfiString::from).collect();
            } else if is_member_function && lifetimebound[0] && !coro_lifetimebound {
                // Here, the implicit object parameter was annotated with [[lifetimebound]].
                if !this_lifetimebound_names.is_empty() {
                    // For view types, forall lifetimebound parameters P, L(*this) : L(P)
                    return_lifetime =
                        this_lifetimebound_names.iter().cloned().map(FfiString::from).collect();
                } else {
                    // For owning types (arity 0), the returned reference borrows from `this`
                    // (the reference &self itself), rather than from `*this`.
                    let this_param = &func.params()[0];
                    if !this_param.type_().explicit_lifetimes().is_empty() {
                        return_lifetime = this_param.type_().explicit_lifetimes().to_vec();
                        lifetime_from_user = true;
                    } else {
                        return_lifetime = vec![FfiString::from(
                            self.bindings.fresh_name_for(&Rc::from("__this")),
                        )];
                    }
                }
            } else {
                // Otherwise, for return value R and forall lifetimebound parameters P, L(P) : L(R).
                // This includes a coroutine's implicit object parameter: the coroutine frame
                // keeps the pointer `this`, so R borrows from the object itself, not from `*this`.
                for _ in 0..self.get_lifetime_arity(func.return_type())? {
                    return_lifetime
                        .push(FfiString::from(self.bindings.fresh_name_for(&Rc::from("__rv"))))
                }
            }
        }
        // C++ `lifetimebound` on `this` says the result may borrow from the object itself, not only
        // from what the object points to. When the result's lifetime is written (e.g.
        // `V $a f() [[clang::lifetimebound]]` on a `$lifetime_params("a")` record), nothing else
        // ties it to `self`, so a result built from a member would outlive the object. Tie it to
        // the borrow of `self` as well: `&'a self` for a result `V<'a>` (`&'a mut self` for a
        // non-`const` method, which keeps the object borrowed for all of `'a`). A pointee accessor
        // that does not borrow from the object should drop `lifetimebound` on `this` and keep the
        // written lifetime.
        let tie_this = return_had_explicit_lifetimes
            && is_member_function
            && lifetimebound[0]
            && !is_constructor
            && !coro_lifetimebound
            && !this_lifetimebound_names.is_empty()
            && func.params()[0].type_().explicit_lifetimes().is_empty();
        // `self` has one lifetime, and constraints between lifetimes are not tracked, so a result
        // with two or more lifetimes can't be tied to it.
        if tie_this && return_lifetime.iter().any(|l| *l != return_lifetime[0]) {
            bail!(
                "lifetimebound: the result of member function {:#?} has more than one lifetime ({:#?}), and `self` can be tied to only one; the function is not supported",
                func.cc_name(),
                &return_lifetime
            );
        }
        let func_name = self.db.debug_name(func.id());
        for (ix, param) in func.params_mut().iter_mut().enumerate() {
            if lifetimebound[ix] || (is_constructor && ix == 0) {
                if is_member_function
                    && ix == 0
                    && !this_lifetimebound_names.is_empty()
                    && !coro_lifetimebound
                {
                    if lifetime_from_user {
                        let matches_this_lifetimes = return_lifetime.len()
                            == this_lifetimebound_names.len()
                            && return_lifetime.iter().zip(this_lifetimebound_names).all(
                                |(raw, bound)| {
                                    self.bindings
                                        .bindings
                                        .get(raw.as_str())
                                        .and_then(|b| b.renamed.last())
                                        == Some(bound)
                                },
                            );
                        if !matches_this_lifetimes {
                            fatal_bail!(
                                "`lifetimebound` lifetime(s) ({}) on `{}` do not match enclosing \
                                 record's lifetime parameters ({})",
                                return_lifetime.iter().map(|l| format!("'{}", l)).join(", "),
                                func_name,
                                this_lifetimebound_names
                                    .iter()
                                    .map(|l| format!("'{}", l))
                                    .join(", "),
                            );
                        }
                    }
                    self.inject_lifetimes_into_this(param, &return_lifetime)?;
                    if tie_this {
                        *param.type_mut().explicit_lifetimes_mut() =
                            vec![return_lifetime[0].clone()].into();
                    }
                } else if !return_lifetime.is_empty()
                    && let Ok(param_arity) = lifetime_arity(self.db, param.type_())
                {
                    if param_arity == return_lifetime.len() {
                        *param.type_mut().explicit_lifetimes_mut() =
                            return_lifetime.as_slice().into();
                    } else if !coro_lifetimebound && param_arity > 0 {
                        fatal_bail!(
                            "lifetimebound: parameter `{}` of `{}` expects {} lifetime(s), \
                             but return/bound annotation has {}",
                            param.identifier().as_str(),
                            func_name,
                            param_arity,
                            return_lifetime.len()
                        );
                    }
                }
            }
        }
        if !is_constructor {
            let return_arity = self.get_lifetime_arity(func.return_type())?;
            if return_arity != return_lifetime.len() {
                if return_had_explicit_lifetimes {
                    fatal_bail!(
                        "wrong number of lifetime arguments for return type of `{}`: expected {}, \
                         found {}",
                        func_name,
                        return_arity,
                        return_lifetime.len()
                    );
                }
                func.return_type_mut().explicit_lifetimes_mut().clear();
            } else {
                *func.return_type_mut().explicit_lifetimes_mut() = return_lifetime.into();
            }
        }
        Ok(())
    }

    fn bind_lifetime_inputs(&mut self, id: Option<ItemId>) -> Result<Vec<Rc<str>>> {
        let mut this_lifetimebound_names = vec![];
        let item = if let Some(id) = id {
            self.db.find_untyped_decl(id)
        } else {
            return Ok(this_lifetimebound_names);
        };
        // Bind inputs from ancestors first.
        self.bind_lifetime_inputs(item.enclosing_item_id())?;
        match item {
            Item::Func(func) => {
                unreserved(func.lifetime_inputs()).for_each(|name| {
                    self.bindings.push_new_binding(&Rc::from(name.as_str()));
                });
            }
            Item::Record(record) => {
                let arity = record_lifetime_arity(self.db, record)?;
                if arity != unreserved(record.lifetime_inputs()).count() {
                    for _ in 0..arity {
                        this_lifetimebound_names
                            .push(self.bindings.push_new_binding(&Rc::from("__implicit")));
                    }
                } else {
                    unreserved(record.lifetime_inputs()).for_each(|name| {
                        this_lifetimebound_names
                            .push(self.bindings.push_new_binding(&Rc::from(name.as_str())));
                    });
                }
            }
            Item::ExistingRustType(existing_rust_type) => {
                existing_rust_type.lifetime_inputs().iter().for_each(|name| {
                    this_lifetimebound_names
                        .push(self.bindings.push_new_binding(&Rc::from(name.as_str())));
                });
            }
            _ => (),
        };
        Ok(this_lifetimebound_names)
    }

    /// Returns an error if `func` is a constructor of `record`, a record with a lifetime parameter
    /// for its template argument, and `func` takes a parameter that may carry a lifetime but is
    /// not tied to that lifetime parameter.
    ///
    /// For such a constructor, the generated binding would be generic over the lifetime parameter
    /// without any input constraining it, so callers could pick any lifetime (e.g. 'static) while
    /// the object actually refers to the (shorter-lived) input.
    ///
    /// Parameters are allowed if they carry the lifetime parameter (as `T` or `const T&` do), if
    /// they are [[lifetimebound]] (which ties them to it), if they are the record itself or
    /// references to it (as in copy and move constructors; see
    /// `tie_self_types_to_template_argument_lifetime`), or if they carry no lifetimes (so the
    /// object can't borrow from them). Constructors without any lifetime-carrying inputs (like
    /// default constructors) can't make the object borrow from anything shorter-lived than
    /// 'static, so they're allowed too.
    fn check_constructor_constrains_template_argument_lifetime(
        &self,
        func: &Func,
        record: &Record,
    ) -> Result<()> {
        if *func.cc_name() != ir::UnqualifiedIdentifier::Constructor {
            return Ok(());
        }
        let Some(lifetime) = record.lifetime_inputs().last() else {
            return Ok(());
        };
        let Some((this_param, params)) = func.params().split_first() else {
            return Ok(());
        };
        if this_param.identifier() != "__this" {
            return Ok(());
        }
        for param in params {
            let ty = param.type_();
            if param.clang_lifetimebound()
                || mentions_lifetime(ty, lifetime)
                || is_record_type(strip_reference(ty), record.id())
                || absl_optional_ref_element_type(self.db, ty).is_some_and(|elem| {
                    is_record_type(&elem, record.id()) && elem.explicit_lifetimes().is_empty()
                })
            {
                continue;
            }
            if !type_may_carry_lifetime(self.db, ty) {
                continue;
            }
            bail!(
                "constructor parameter `{}` of `{}` may carry a lifetime, but neither has the \
                 lifetime of the template argument nor is marked [[clang::lifetimebound]]; the \
                 lifetime parameter '{} would be unconstrained",
                param.identifier().as_str(),
                record.cc_name(),
                lifetime,
            );
        }
        Ok(())
    }

    /// Transforms a function to use default lifetime rules.
    fn add_lifetime_to_func(&mut self, func: &Func) -> Result<Func> {
        // Reserved names are ignored as if absent (see `RESERVED_ATTRIBUTES`);
        // `generate_function` warns about them.
        let func = strip_reserved_from_func(func).item;
        let func = &func;
        // Borrowed as-is: the validators below only read its name and unreserved lifetime
        // parameters, so cloning it to strip reserved names would cost a `Record` clone per method.
        let enclosing_record: Option<&Record> = func.enclosing_item_id().and_then(|record_id| {
            match self.db.find_untyped_decl(record_id) {
                Item::Record(r) => Some(r.as_ref()),
                _ => None,
            }
        });
        let ancestor_template_argument_lifetimes =
            collect_ancestor_template_argument_lifetimes(self.db, func.enclosing_item_id());
        validate_func_annotations(
            self.db,
            func,
            enclosing_record,
            &ancestor_template_argument_lifetimes,
        )?;
        let template_argument_record = func
            .enclosing_item_id()
            .and_then(|record_id| record_with_template_argument_lifetime(self.db, record_id));
        if let Some(record) = &template_argument_record {
            self.check_constructor_constrains_template_argument_lifetime(func, record)?;
        }
        let mut new_func = func.clone();
        let mut state = LifetimeState::Unseen;
        let mut this_state = LifetimeState::Unseen;
        let mut had_this = false;
        new_func.lifetime_inputs_mut().clear();
        // Option that we generate a new LifetimeDefaults per Item that we're importing, so we don't
        // need to pop these bindings. (We *do* need to worry about unbinding names for internal
        // binders, like function types.)
        let this_lifetimebound_names = self.bind_lifetime_inputs(func.enclosing_item_id())?;
        // Rename local bindings (and remember how we've renamed them).
        func.lifetime_inputs().iter().for_each(|name| {
            new_func
                .lifetime_inputs_mut()
                .push(FfiString::from(self.bindings.push_new_binding(&Rc::from(name.as_str()))));
        });
        self.lower_clang_annotations(&mut new_func, &this_lifetimebound_names)?;
        if let Some(record) = &template_argument_record {
            tie_self_types_to_template_argument_lifetime(
                self.db,
                &mut new_func,
                record.id(),
                record.lifetime_inputs(),
                /* is_friend= */ false,
            );
        } else if let Some(record) = func
            .adl_enclosing_record()
            .and_then(|record_id| record_with_template_argument_lifetime(self.db, record_id))
            && let Some(lifetime) = record.lifetime_inputs().last()
        {
            // A friend function defined in the record isn't a member, so the record's lifetime
            // parameter isn't in scope. Give the function its own, shared by all of its uses of
            // the record.
            if tie_self_types_to_template_argument_lifetime(
                self.db,
                &mut new_func,
                record.id(),
                std::slice::from_ref(lifetime),
                /* is_friend= */ true,
            ) {
                new_func.lifetime_inputs_mut().push(FfiString::from(
                    self.bindings.push_new_binding(&Rc::from(lifetime.as_str())),
                ));
            }
        }
        let func_declared_inputs: Vec<&str> =
            func.lifetime_inputs().iter().map(|s| s.as_str()).collect();
        validate_bound_result_lifetimes(
            self.db,
            &new_func,
            enclosing_record,
            &func_declared_inputs,
            &ancestor_template_argument_lifetimes,
        )?;
        for param in new_func.params() {
            validate_cc_type_lifetimes(self.db, param.type_())?;
        }
        validate_cc_type_lifetimes(self.db, new_func.return_type())?;
        let mut lifetime_inputs: Vec<Rc<str>> =
            new_func.lifetime_inputs().iter().map(|s| Rc::from(s.as_str())).collect();
        for (ix, param) in new_func.params_mut().iter_mut().enumerate() {
            let is_constructor = *func.cc_name() == ir::UnqualifiedIdentifier::Constructor;
            // `this` in a constructor is strange. The !is_constructor restriction fixes some
            // situations where we would bind a `'__this` in a constructor and then not use it
            // (because the actual `__this` is a void*).
            let is_this = ix == 0 && param.identifier().as_str() == "__this" && !is_constructor;
            had_this |= is_this;
            let name_hint = Rc::from(param.identifier().as_str());
            let LifetimeResult { ty: new_type, state: new_state, this_state: new_this_state } =
                self.add_lifetime_to_input_type(
                    is_this,
                    Some(&name_hint),
                    &mut lifetime_inputs,
                    param.type_(),
                    if is_this { Some(&this_lifetimebound_names) } else { None },
                )?;
            state.update(&new_state);
            this_state.update(&new_this_state);
            param.set_type(new_type);
        }
        let lifetime = match this_state {
            LifetimeState::Unseen => self.get_lifetime_for_state(&state),
            _ => self.get_lifetime_for_state(&this_state),
        };
        let return_type_val = new_func.return_type().clone();
        let return_type = self.add_lifetime_to_output_type(
            &lifetime,
            state == LifetimeState::Unseen,
            &mut lifetime_inputs,
            &return_type_val,
        )?;
        *new_func.lifetime_inputs_mut() = lifetime_inputs.into_iter().collect();
        new_func.set_return_type(return_type);
        if had_this {
            // See if we can promote the type of `this` to a reference.
            let this = new_func.params_mut().get_mut(0).unwrap();
            if !this.type_().explicit_lifetimes().is_empty()
                && let CcTypeVariant::Pointer(pty) = this.type_mut().variant_mut()
            {
                pty.set_kind(PointerTypeKind::LValueRef);
            }
        }
        Ok(new_func)
    }

    /// Transforms a record to use default lifetime rules.
    fn add_lifetime_to_record(&mut self, record: &Record) -> Result<Record> {
        let record = strip_reserved_from_record(record).item;
        let record = &record;
        let mut new_record = record.clone();
        self.bind_lifetime_inputs(record.enclosing_item_id())?;
        let arity = record_lifetime_arity(self.db, record)?;
        for field in record.fields() {
            validate_cc_type_lifetimes(self.db, field.type_())?;
        }
        if new_record.lifetime_inputs().is_empty() {
            // Record any implicit lifetime parameters.
            for _ in 0..arity {
                new_record
                    .lifetime_inputs_mut()
                    .push(FfiString::from(self.bindings.push_new_binding(&Rc::from("__implicit"))));
            }
        } else {
            new_record.lifetime_inputs_mut().clear();
            // Rename local bindings (and remember how we've renamed them).
            record.lifetime_inputs().iter().for_each(|name| {
                new_record.lifetime_inputs_mut().push(FfiString::from(
                    self.bindings.push_new_binding(&Rc::from(name.as_str())),
                ));
            });
        }
        Ok(new_record)
    }

    /// Transforms a type alias to use default lifetime rules.
    fn add_lifetime_to_type_alias(&mut self, type_alias: &TypeAlias) -> Result<TypeAlias> {
        let (type_alias, _) = strip_reserved_from_type_alias(type_alias);
        let type_alias = &type_alias;
        let mut new_type_alias = type_alias.clone();
        self.bind_lifetime_inputs(type_alias.enclosing_item_id())?;
        // TODO(b/517949862): Right now we don't allow users to explicitly bind lifetime parameters.
        if !type_alias.lifetime_inputs().is_empty() {
            fatal_bail!(
                "b/517949862: type alias `{}` cannot declare `$lifetime_params(...)`",
                type_alias.cc_name(),
            );
        }
        validate_cc_type_lifetimes(self.db, type_alias.underlying_type())?;
        let mut underlying_lifetimes = vec![];
        collect_lifetimes(type_alias.underlying_type(), &mut underlying_lifetimes);
        for name in underlying_lifetimes {
            if !BUILTIN_LIFETIMES.contains(&name.as_ref()) {
                fatal_bail!(
                    "lifetime `'{}'` in underlying type of type alias `{}` is not bound",
                    name,
                    type_alias.cc_name(),
                );
            }
        }
        if type_alias.underlying_type().explicit_lifetimes().is_empty()
            && let Ok(lifetime_arity) = self.get_lifetime_arity(type_alias.underlying_type())
        {
            for it in 0..lifetime_arity {
                let new_name = FfiString::from(
                    self.bindings.push_new_binding(&Rc::from(format!("__alias{}", it))),
                );
                new_type_alias.lifetime_inputs_mut().push(new_name.clone());
                new_type_alias.underlying_type_mut().explicit_lifetimes_mut().push(new_name);
            }
        }
        Ok(new_type_alias)
    }

    /// Since we keep all item ids stable, we only have to deep-clone the objects that we need to
    /// change. We may need to introduce lifetime param binders whenever we see a type (but not on
    /// decls).
    fn add_lifetime_to_item(&mut self, item: &Item) -> Result<Item> {
        match item {
            Item::Func(func) => {
                Ok(Item::Func(self.db.lifetime_defaults_transform_func(func.clone())?))
            }
            Item::Record(record) => {
                Ok(Item::Record(self.db.lifetime_defaults_transform_record(record.clone())?))
            }
            Item::TypeAlias(type_alias) => Ok(Item::TypeAlias(
                self.db.lifetime_defaults_transform_type_alias(type_alias.clone())?,
            )),
            _ => Ok(item.clone()),
        }
    }
}

/// Creates a copy of `func` with default lifetimes filled in.
pub fn lifetime_defaults_transform_func(
    db: &BindingsGenerator<'_>,
    func: FfiRc<Func>,
) -> Result<FfiRc<Func>> {
    Ok(FfiRc::new(LifetimeDefaults::new(db).add_lifetime_to_func(&func)?))
}

/// Returns the lifetime parameters of the transformed `record` that must be invariant
/// (b/589368736): all of them, in the order of `record.lifetime_inputs()`.
///
/// A record lifetime that C++ can store into through a shared reference to the record, or
/// through a copy of it, must not shrink, or safe Rust could store a short-lived value into a
/// long-lived record. C++ can do that through a `mutable` field, a `const` method, a friend, a
/// static member, another record's method, or any helper written against the public API, and
/// such a writer can live in any target that sees the record. No rule that looks for writers in
/// the record's declaration can prove a lifetime covariant, so every generated record lifetime is
/// invariant.
/// Hand-written views such as `cc_std::std::string_view` are not generated here and keep their
/// own variance.
pub fn invariant_record_lifetimes(record: &Record) -> Vec<Rc<str>> {
    record.lifetime_inputs().iter().map(|l| Rc::from(l.as_str())).collect()
}

/// Creates a copy of `record` with default lifetimes filled in.
pub fn lifetime_defaults_transform_record(
    db: &BindingsGenerator<'_>,
    record: FfiRc<Record>,
) -> Result<FfiRc<Record>> {
    Ok(FfiRc::new(LifetimeDefaults::new(db).add_lifetime_to_record(&record)?))
}

/// Creates a copy of `type_alias` with default lifetimes filled in.
pub fn lifetime_defaults_transform_type_alias(
    db: &BindingsGenerator<'_>,
    type_alias: FfiRc<TypeAlias>,
) -> Result<FfiRc<TypeAlias>> {
    Ok(FfiRc::new(LifetimeDefaults::new(db).add_lifetime_to_type_alias(&type_alias)?))
}

/// Creates a copy of `item` with default lifetimes filled in.
pub fn lifetime_defaults_transform_item(db: &BindingsGenerator<'_>, item: Item) -> Result<Item> {
    LifetimeDefaults::new(db).add_lifetime_to_item(&item)
}

/// Helper to transform a slice of nested items.
fn transform_children(db: &BindingsGenerator<'_>, children: &[Item]) -> Result<Vec<Item>> {
    let mut transformed_children = Vec::with_capacity(children.len());
    for c in children {
        transformed_children.push(transform_item(db, c)?);
    }
    Ok(transformed_children)
}

/// Recursively traverses and transforms an Item and its nested children.
fn transform_item(db: &BindingsGenerator<'_>, item: &Item) -> Result<Item> {
    let mut transformed = db.lifetime_defaults_transform_item(item.clone())?;

    match &mut transformed {
        Item::Record(record) => {
            let mut record = (**record).clone();
            let children = transform_children(db, record.children())?;
            record.set_children(children.into());
            transformed = Item::Record(FfiRc::new(record));
        }
        Item::Namespace(ns) => {
            let mut ns = (**ns).clone();
            ns.set_children(transform_children(db, ns.children())?.into());
            transformed = Item::Namespace(FfiRc::new(ns));
        }
        _ => {}
    }
    Ok(transformed)
}

/// Creates a copy of `ir` with default lifetimes filled in. This is mostly useful for testing;
/// prefer to transform items on demand.
pub fn lifetime_defaults_transform(db: &BindingsGenerator<'_>, ir: &IR) -> Result<IR> {
    let mut top_level_items: BTreeMap<BazelLabel, Vec<Item>> = BTreeMap::new();
    for (target, items) in &ir.tree_ir().top_level_items {
        let transformed_roots = items.iter().map(|item| transform_item(db, item)).try_collect()?;
        top_level_items.insert(target.clone(), transformed_roots);
    }

    Ok(ir::make_ir(TreeIR {
        public_headers: ir.tree_ir().public_headers.clone(),
        current_target: ir.tree_ir().current_target.clone(),
        crate_root_path: ir.tree_ir().crate_root_path.clone(),
        crubit_features: ir.tree_ir().crubit_features.clone(),
        crate_names: ir.tree_ir().crate_names.clone(),
        reexported_namespaces: ir.tree_ir().reexported_namespaces.clone(),
        unstable_rust_features: ir.tree_ir().unstable_rust_features.clone(),
        top_level_items,
    }))
}
