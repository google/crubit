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
        if db.decl_lifetime_arity(base.base_record_id()).unwrap_or(0) > 0 {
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

/// Appends every lifetime name written anywhere in `ty` to `out`, in order, without duplicates.
fn collect_lifetimes(ty: &CcType, out: &mut Vec<Rc<str>>) {
    for l in ty.explicit_lifetimes() {
        if !out.iter().any(|o| o.as_ref() == l.as_str()) {
            out.push(Rc::from(l.as_str()));
        }
    }
    match ty.variant() {
        CcTypeVariant::Pointer(pty) => collect_lifetimes(pty.pointee_type(), out),
        CcTypeVariant::ConstantArray(arr) => collect_lifetimes(arr.element_type(), out),
        _ => {}
    }
    for arg in ty.template_args() {
        collect_lifetimes(arg, out);
    }
}

/// Replaces the lifetime `name` with `unknown` everywhere in `ty`.
fn replace_lifetime_with_unknown(ty: &mut CcType, name: &str) {
    for l in ty.explicit_lifetimes_mut().iter_mut() {
        if l.as_str() == name {
            *l = FfiString::from(UNKNOWN);
        }
    }
    match ty.variant_mut() {
        CcTypeVariant::Pointer(pty) => {
            let mut pointee = pty.pointee_type().clone();
            replace_lifetime_with_unknown(&mut pointee, name);
            pty.set_pointee_type(pointee);
        }
        CcTypeVariant::ConstantArray(arr) => {
            let mut element = arr.element_type().clone();
            replace_lifetime_with_unknown(&mut element, name);
            arr.set_element_type(element);
        }
        _ => {}
    }
    for arg in ty.template_args_mut().iter_mut() {
        replace_lifetime_with_unknown(arg, name);
    }
}

/// The name of the lifetime that Crubit does not know (`$(unknown)` in C++).
const UNKNOWN: &str = "unknown";

/// Returns the lifetime names written on the result of `func` that nothing binds: not `'static`
/// or `'unknown`, not a lifetime of the enclosing record (`enclosing_names`), and not written on
/// any parameter (including `__this`). Such a name would otherwise become a generic lifetime
/// that the caller is free to pick (b/589394789).
pub fn unbound_result_names(func: &Func, enclosing_names: &HashSet<Rc<str>>) -> Vec<Rc<str>> {
    let mut names = vec![];
    collect_lifetimes(func.return_type(), &mut names);
    names.retain(|name| {
        name.as_ref() != "static"
            && name.as_ref() != UNKNOWN
            && !enclosing_names.contains(name)
            && !func.params().iter().any(|param| mentions_lifetime(param.type_(), name))
    });
    names
}

/// If `ty` is the record `record_id` (or a reference to it) without explicit lifetimes, gives it
/// `lifetimes` and returns true.
fn tie_record_type_to_lifetimes(
    ty: &mut CcType,
    record_id: ItemId,
    lifetimes: &[FfiString],
) -> bool {
    let record_type = strip_reference(ty);
    if !is_record_type(record_type, record_id) || !record_type.explicit_lifetimes().is_empty() {
        return false;
    }
    let mut record_type = record_type.clone();
    *record_type.explicit_lifetimes_mut() = lifetimes.into();

    match ty.variant_mut() {
        // `ty` is a reference to the record.
        CcTypeVariant::Pointer(pty) => {
            pty.set_pointee_type(record_type);
        }
        _ => *ty = record_type,
    }
    true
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
        if param.clang_lifetimebound() {
            // Already tied to some lifetime by `lower_clang_annotations`.
            continue;
        }
        tied |= tie_record_type_to_lifetimes(param.type_mut(), record_id, record_lifetimes);
    }
    let is_constructor = *func.cc_name() == ir::UnqualifiedIdentifier::Constructor;
    let tie_return = is_friend || (is_non_static_member_function && !is_constructor);
    if tie_return && as_reference(func.return_type()).is_some() {
        tied |= tie_record_type_to_lifetimes(func.return_type_mut(), record_id, record_lifetimes);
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
    StrippedOfReserved { item: new_record, reserved_names: found }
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

    // If the record has explicit lifetime inputs set, use those. Reserved names are not
    // lifetimes (see `RESERVED_ATTRIBUTES`).
    let declared = unreserved(rc.lifetime_inputs()).count();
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
    /// The lifetime names written on the result that nothing binds, in the order in which they
    /// appear (see `unbound_result_names`). Set by `add_lifetime_to_func`.
    unbound_result_names: Vec<Rc<str>>,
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
        LifetimeDefaults { db, bindings: BindingContext::new(), unbound_result_names: vec![] }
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
                };
                let (explicit_lifetimes, state) = if !ty.explicit_lifetimes().is_empty() {
                    if ty.explicit_lifetimes().len() == arity {
                        self.bind_explicit_lifetimes(ty.explicit_lifetimes(), new_bindings)
                    } else {
                        (vec![], LifetimeState::Unknown)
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
                            new_ty.explicit_lifetimes_mut().clear();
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
                };
                Ok(new_ty)
            }
            CcTypeVariant::Pointer(pty) if pty.kind() == PointerTypeKind::LValueRef => {
                let mut new_ty = ty.clone();
                // A reference whose lifetime Crubit does not know can't be a Rust reference: the
                // caller could pick any lifetime for it (b/589394789). Bind it conservatively as
                // a non-null raw pointer.
                if ty.explicit_lifetimes().iter().any(|l| {
                    self.bindings
                        .bindings
                        .get(l.as_str())
                        .and_then(|b| b.renamed.last())
                        .map(|renamed| renamed.as_ref() == UNKNOWN)
                        == Some(true)
                }) {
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
                    return Ok(new_ty);
                }
                // If there's a previously-annotated lifetime, use that.
                if !ty.explicit_lifetimes().is_empty() {
                    *new_ty.explicit_lifetimes_mut() = ty
                        .explicit_lifetimes()
                        .iter()
                        .map(|l| {
                            let l_rc = Rc::from(l.as_str());
                            self.bindings.get_or_push_new_binding(&l_rc, |name| {
                                new_bindings.push(name.clone())
                            })
                        })
                        .collect();

                    // TODO(zarko): Recurse on pty.pointee_type and replace new_ty.variant.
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
            // A raw pointer keeps its pointee as written, except for lifetimes that Crubit does
            // not know: those are dropped, as behind a reference (b/589394789). The pointee is
            // then formatted with `'static`, which is harmless behind a raw pointer.
            CcTypeVariant::Pointer(pty) if mentions_lifetime(pty.pointee_type(), UNKNOWN) => {
                let pointee_type = self.add_lifetime_to_output_type(
                    &vec![],
                    false,
                    new_bindings,
                    pty.pointee_type(),
                )?;
                let mut new_ty = ty.clone();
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
            bail!("lifetime mismatch on implicit `this`: provided in code: {:#?} vs expected by inference: {:#?}", pty.pointee_type().explicit_lifetimes(), lifetimes);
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
                    return_lifetime = param.type_().explicit_lifetimes().to_vec();
                } else if !param.type_().explicit_lifetimes().is_empty()
                    && param.type_().explicit_lifetimes() != return_lifetime.as_slice()
                {
                    // If there's a conflict between what we believe is the [[lifetimebound]]
                    // lifetime and the one annotated on a parameter, return a diagnostic.
                    bail!(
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
        for (ix, param) in func.params_mut().iter_mut().enumerate() {
            if lifetimebound[ix] || (is_constructor && ix == 0) {
                if is_member_function
                    && ix == 0
                    && !this_lifetimebound_names.is_empty()
                    && !coro_lifetimebound
                {
                    self.inject_lifetimes_into_this(param, &return_lifetime)?;
                } else {
                    *param.type_mut().explicit_lifetimes_mut() = return_lifetime.as_slice().into();
                }
            }
        }
        if !is_constructor {
            // It's possible here that [[lifetimebound]] was used incorrectly, and that the
            // return type doesn't bind |return_lifetime| lifetimes. Don't reject the program.
            // Instead, if we can detect the arity mismatch, clear out the return type's lifetimes
            // (effectively treating the return type as a raw type).
            let return_arity = self.get_lifetime_arity(func.return_type())?;
            if return_arity != return_lifetime.len() {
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
            {
                continue;
            }
            // Function pointers only ever have a 'static lifetime. Otherwise, if we can't
            // determine the arity, conservatively assume that the type carries lifetimes.
            let carries_lifetimes = match ty.variant() {
                CcTypeVariant::FuncPointer(_) => false,
                _ => lifetime_arity(self.db, ty).unwrap_or(1) > 0,
            };
            if !carries_lifetimes {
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
        let enclosing_names: HashSet<Rc<str>> = self.bindings.bindings.keys().cloned().collect();
        // Rename local bindings (and remember how we've renamed them).
        func.lifetime_inputs().iter().for_each(|name| {
            new_func
                .lifetime_inputs_mut()
                .push(FfiString::from(self.bindings.push_new_binding(&Rc::from(name.as_str()))));
        });
        self.lower_clang_annotations(&mut new_func, &this_lifetimebound_names)?;
        // A lifetime written on the result that nothing binds would become a generic lifetime
        // that the caller picks, as permissive as 'static (b/589394789). It is not a lifetime
        // input; below, it is treated as unknown. `generate_function` warns about it.
        let unbound_names = unbound_result_names(&new_func, &enclosing_names);
        for name in &unbound_names {
            if let Some(renamed) =
                self.bindings.bindings.get(name).and_then(|b| b.renamed.last()).cloned()
            {
                let kept = new_func
                    .lifetime_inputs()
                    .iter()
                    .filter(|l| l.as_str() != renamed.as_ref())
                    .cloned()
                    .collect();
                *new_func.lifetime_inputs_mut() = kept;
            }
        }
        if let Some(record) = &template_argument_record {
            tie_self_types_to_template_argument_lifetime(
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
        let mut return_type_val = new_func.return_type().clone();
        // The result is then bound conservatively; see `add_lifetime_to_output_type`.
        for name in &unbound_names {
            replace_lifetime_with_unknown(&mut return_type_val, name);
        }
        self.unbound_result_names = unbound_names;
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
        if new_record.lifetime_inputs().is_empty() {
            // Record any implicit lifetime parameters.
            let arity = record_lifetime_arity(self.db, record)?;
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
        // If the underlying type has any explicit lifetime arguments, we preserve those; otherwise,
        // we rebind all parameters.
        if !type_alias.lifetime_inputs().is_empty() {
            bail!(
                "b/517949862: type alias {} has explicit lifetime inputs: {:#?}",
                type_alias.cc_name(),
                type_alias.lifetime_inputs()
            );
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

/// Implementation of `BindingsGenerator::unbound_result_lifetimes`.
///
/// Returns the lifetime names written on the result of `func` that nothing binds, which
/// `lifetime_defaults_transform_func` treats as unknown (b/589394789). See
/// `unbound_result_names`. A memoized query, so that the bindings of a function run this extra
/// transform pass at most once.
pub fn unbound_result_lifetimes(
    db: &BindingsGenerator<'_>,
    func: FfiRc<Func>,
) -> Result<Rc<[Rc<str>]>> {
    let mut defaults = LifetimeDefaults::new(db);
    defaults.add_lifetime_to_func(&func)?;
    Ok(defaults.unbound_result_names.into())
}

/// Returns whether `lifetime_defaults_transform_func` treats a lifetime on the result of `func`
/// as unknown: it is written `$(unknown)`, or nothing binds it (see `unbound_result_lifetimes`).
pub fn result_has_unknown_lifetime(db: &BindingsGenerator<'_>, func: FfiRc<Func>) -> Result<bool> {
    Ok(mentions_lifetime(func.return_type(), UNKNOWN)
        || !db.unbound_result_lifetimes(func)?.is_empty())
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
