// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use crate::code_snippet::{ApiSnippets, NoBindingsReason, ResolvedName};
use crate::function_types::{FunctionBinding, FunctionId, GeneratedFunction};
use crate::rs_snippet::{LifetimeOptions, RsTypeKind, UnsafeReason};
use arc_anyhow::{anyhow, Error, Result};
use code_gen_utils::{make_rs_ident, CommonTokens};
use crubit_abi_type::CrubitAbiType;
use error_report::{bail, ensure, ErrorReporting, ReportFatalError};
use heck::ToSnakeCase;
use ir::{
    CcType, CcTypeVariant, Enum, FfiRc, Field, Func, GenericItem, Record, UnqualifiedIdentifier, IR,
};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt::{Arguments, Write as _};
use std::rc::Rc;
use std::sync::Arc;

#[derive(Default)]
struct InternerImpl {
    buf: String,
    interned: HashSet<Rc<str>>,
    causes: HashMap<(ir::ItemId, ir::FormattedError), Error>,
}

impl InternerImpl {
    fn intern(&mut self, args: Arguments<'_>) -> Rc<str> {
        self.buf.write_fmt(args).unwrap();
        let rc = if let Some(interned) = self.interned.get(self.buf.as_str()) {
            Rc::clone(interned)
        } else {
            let rc = Rc::from(self.buf.as_str());
            self.interned.insert(Rc::clone(&rc));
            rc
        };

        self.buf.clear();
        if self.buf.capacity() > 1024 {
            self.buf.shrink_to(1024);
        }
        rc
    }
}

/// A basic string interner that hands out `Rc<str>` handles to keep lifetimes simple.
///
/// Note that this type is just a big memory leak until it drops, but since Crubit builds up
/// everything once before finishing, this is to be expected.
///
/// To intern a string, use `intern!(interner, "string {}", args)`.
#[derive(Default)]
pub struct Interner {
    imp: RefCell<InternerImpl>,
}

impl Interner {
    pub fn new() -> Self {
        Self::default()
    }

    /// Interns a `format_args!()` value and hands it back as an `Rc<str>`.
    ///
    /// Don't call this function directly, use `intern!(interner, ...)` instead.
    pub fn intern(&self, args: Arguments<'_>) -> Rc<str> {
        self.imp.borrow_mut().intern(args)
    }

    pub fn record_cause(&self, item_id: ir::ItemId, error: ir::FormattedError, cause: Error) {
        self.imp.borrow_mut().causes.insert((item_id, error), cause);
    }

    pub fn cause(&self, item_id: ir::ItemId, error: &ir::FormattedError) -> Option<Error> {
        self.imp.borrow().causes.get(&(item_id, error.clone())).cloned()
    }
}

/// Interns a `format_args!()` value and hands it back as an `Rc<str>`.
///
/// # Examples
///
/// ```
/// let interner = Interner::new();
/// for i in 0..10 {
///     process(intern!(interner, "thing_{}", i % 2));
/// }
/// // "thing_0" and "thing_1" will be allocated once each.
/// ```
#[macro_export]
macro_rules! intern {
    ($interner:expr, $($args:tt)*) => {
        $interner.intern(::core::format_args!($($args)*))
    };
}

#[derive(Copy, Clone)]
pub struct CodegenFunctions {
    pub generate_enum: fn(&BindingsGenerator<'_>, FfiRc<Enum>) -> Result<ApiSnippets>,
    pub generate_item: fn(&BindingsGenerator<'_>, ir::Item) -> Result<ApiSnippets>,
    pub generate_record: fn(&BindingsGenerator<'_>, FfiRc<Record>) -> Result<ApiSnippets>,
}

memoized::query_group! {
    pub struct BindingsGenerator<'db> {
        #[input]
        fn ir(&self) -> &'db IR;

        #[input]
        fn errors(&self) -> &'db dyn ErrorReporting;

        #[input]
        /// A collection of errors that should cause bindings generation to fail.
        ///
        /// These errors should be issued only in response to misusage of Crubit itself, such as
        /// incorrect use of Crubit-specific annotations.
        fn fatal_errors(&self) -> &'db dyn ReportFatalError;

        #[input]
        fn is_golden_test(&self) -> bool;

        #[input]
        /// Feature flag enabling Kythe annotations
        fn kythe_annotations(&self) -> bool;

        #[input]
        fn codegen_functions(&self) -> CodegenFunctions;

        #[input]
        fn interner(&self) -> &'db Interner;

        #[input]
        #[return_ref]
        /// Returns the set of common tokens.
        ///
        /// Implementation: common/code_gen_utils.rs?q=function:new+class:CommonTokens
        fn tokens(&self) -> &CommonTokens;

        #[break_cycles_with = Err(anyhow!("Cycle detected: decl_lifetime_arity"))]
        fn decl_lifetime_arity(&self, item_id: ir::ItemId) -> Result<usize>;

        #[break_cycles_with = None]
        /// Returns whether the given Rust type is an unsafe type, such as a raw pointer.
        ///
        /// Returns `None` if the type is safe.
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/lib.rs?q=function:rs_type_kind_safety
        fn rs_type_kind_safety(&self, rs_type_kind: RsTypeKind) -> Option<UnsafeReason>;

        #[break_cycles_with = None]
        /// Returns whether the given Rust type contains an `ExistingRustType` whose lifetimes are
        /// unknown (lowered to `::crubit_support::Unsafe<T<'static>>` or `T<'_>`), looking through
        /// pointers, references, aliases, and template and bridge arguments.
        ///
        /// Returns `None` if all lifetimes are known.
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/lib.rs?q=function:unknown_lifetime_safety
        fn unknown_lifetime_safety(&self, rs_type_kind: RsTypeKind) -> Option<UnsafeReason>;

        #[break_cycles_with = Err(anyhow!("Cycle detected: lifetime_defaults_transform_item"))]
        fn lifetime_defaults_transform_item(&self, item: ir::Item) -> Result<ir::Item>;
        #[break_cycles_with = Err(anyhow!("Cycle detected: lifetime_defaults_transform_record"))]
        fn lifetime_defaults_transform_record(&self, record: FfiRc<ir::Record>) -> Result<FfiRc<ir::Record>>;
        #[break_cycles_with = Err(anyhow!("Cycle detected: lifetime_defaults_transform_func"))]
        fn lifetime_defaults_transform_func(&self, func: FfiRc<ir::Func>) -> Result<FfiRc<ir::Func>>;
        #[break_cycles_with = Err(anyhow!("Cycle detected: lifetime_defaults_transform_type_alias"))]
        fn lifetime_defaults_transform_type_alias(&self, type_alias: FfiRc<ir::TypeAlias>) -> Result<FfiRc<ir::TypeAlias>>;

        #[break_cycles_with = None]
        /// Returns whether the given field is unsafe to access.
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/lib.rs?q=function:record_field_safety
        fn record_field_safety(&self, record: FfiRc<ir::Record>, field_index: usize) -> Option<UnsafeReason>;

        #[break_cycles_with = None]
        /// Returns whether the given record is unsafe.
        ///
        /// A record may be unsafe due to an explicitly annotation, or by being a union,
        /// or by having an unsafe public field (see `record_field_safety`).
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/lib.rs?q=function:record_safety
        fn record_safety(&self, record: FfiRc<Record>) -> Option<UnsafeReason>;

        #[return_ref]
        /// Returns whether the given item has bindings, or an error if the item is not supported.
        fn has_bindings(&self, item: ir::Item) -> Result<(), &NoBindingsReason>;

        /// Returns the Rust type kind of the given C++ type, optionally filling in missing
        /// reference lifetimes with the elided lifetime (`'_`).
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/rs_type_kind.rs?q=function:rs_type_kind_with_lifetime_elision
        fn rs_type_kind_with_lifetime_elision_memoized(&self, cc_type: Rc<CcType>, lifetime_options: LifetimeOptions) -> Result<RsTypeKind>;

        #[return_ref]
        /// Returns the generated bindings for the given function.
        ///
        /// `derived_record` is a derived class type which re-exports `func` as a
        /// method on this record. `func` must be a method on a base class of
        /// `derived_record`, if present.
        ///
        /// Returns:
        ///
        ///  * `Err(_)`: couldn't import the function, emit an `UnsupportedItem`.
        ///  * `Ok(None)`: the function imported as "nothing". (For example, a defaulted
        ///    destructor might be mapped to no `Drop` impl at all.)
        ///  * `Ok(GeneratedFunction)`: The Rust function definition,
        ///    thunk FFI definition, and function ID.
        ///
        /// Note that unlike other `generate_*` functions, this function may return `Ok()` but still
        /// fail to generate bindings (if `GeneratedFunction.status` is `Err`), and may fail
        /// to generate bindings even if `has_bindings` would return `Ok`. In general, one cannot
        /// rely on the bindings of a function being generated correctly, except for `Drop`.
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/generate_function.rs?q=function:generate_function
        fn generate_function(&self, func: FfiRc<Func>, derived_record: Option<FfiRc<Record>>) -> Result<Option<&GeneratedFunction>>;

        #[return_ref]
        /// You should call is_function_ambiguous() instead.
        ///
        /// Identifies all functions having overloads that we can't import (yet).
        ///
        /// TODO(b/213280424): Implement support for overloaded functions.
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/generate_function.rs?q=function:overload_sets
        fn overload_sets(&self) -> &HashMap<Rc<FunctionId>, Option<ir::ItemId>>;

        /// Returns whether the given record either implements or derives the Clone
        /// trait.
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/generate_function.rs?q=function:is_record_clonable
        fn is_record_clonable(&self, record: FfiRc<Record>) -> bool;

        #[return_ref]
        /// Returns the generated bindings metadata for a function with the given
        /// name and param types. If none exists, returns `None`.
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/generate_function.rs?q=function:get_binding
        fn get_binding_memoized(
            &self,
            expected_function_name: Rc<UnqualifiedIdentifier>,
            expected_param_types: Rc<[RsTypeKind]>,
        ) -> Option<&FunctionBinding>;

        #[return_ref]
        /// Returns a collection of unqualified member functions of the given record.
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/generate_struct_and_union.rs?q=function:collect_unqualified_member_functions
        fn collect_unqualified_member_functions(
            &self,
            record: FfiRc<Record>,
        ) -> &[FfiRc<Func>];

        #[return_ref]
        /// Returns the `CrubitAbiType` for the given `RsTypeKind`.
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/lib.rs?q=function:crubit_abi_type
        fn crubit_abi_type(&self, rs_type_kind: RsTypeKind) -> Result<&CrubitAbiType>;

        #[return_ref]
        /// Resolves names to a map from name to ResolvedName.
        ///
        /// This checks both type and value namespaces.
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/has_bindings.rs?q=function:resolve_names
        fn resolve_names(&self, parent: FfiRc<Record>) -> Result<&HashMap<Rc<str>, ResolvedName>>;

        #[return_ref]
        /// Counts how many functions have the given mangled name.
        /// Returns a map from a mangled name to the number of times it occurs in the IR.
        ///
        /// This is used to detect duplicate mangled names (which may currently
        /// result in conflicting thunk names and build errors, unless such
        /// bindings are skipped).
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/generate_function.rs?q=function:mangled_name_counts
        fn mangled_name_counts(&self) -> &HashMap<Rc<str>, usize>;

        #[return_ref]
        /// Returns the formatted errors for the given unsupported item.
        ///
        /// Implementation: rs_bindings_from_cc/generate_bindings/lib.rs?q=function:unsupported_item_errors
        fn unsupported_item_errors(&self, item: FfiRc<ir::UnsupportedItem>) -> &[Error];
    }
}

impl<'db> BindingsGenerator<'db> {
    pub fn get_binding(
        &self,
        expected_function_name: UnqualifiedIdentifier,
        expected_param_types: Rc<[RsTypeKind]>,
    ) -> Option<&FunctionBinding> {
        self.get_binding_memoized(Rc::new(expected_function_name), expected_param_types)
    }

    pub fn rs_type_kind_with_lifetime_elision(
        &self,
        cc_type: CcType,
        lifetime_options: LifetimeOptions,
    ) -> Result<RsTypeKind> {
        self.rs_type_kind_with_lifetime_elision_memoized(Rc::new(cc_type), lifetime_options)
    }

    /// Returns the generated bindings for the given enum.
    ///
    /// Implementation: <http://rs_bindings_from_cc/generate_bindings/generate_enum.rs?q=function:generate_enum>
    pub fn generate_enum(&self, enum_: FfiRc<Enum>) -> Result<ApiSnippets> {
        (self.codegen_functions().generate_enum)(self, enum_)
    }

    /// Returns the generated bindings for an item, or `Err` if bindings generation
    /// failed in such a way as to make the generated bindings as a whole invalid.
    ///
    /// Implementation: <http://rs_bindings_from_cc/generate_bindings/lib.rs?q=function:generate_item>
    pub fn generate_item(&self, item: ir::Item) -> Result<ApiSnippets> {
        (self.codegen_functions().generate_item)(self, item)
    }

    /// Returns the generated bindings for the given record, along with associated safety
    /// assertions.
    ///
    /// Implementation: <http://rs_bindings_from_cc/generate_bindings/generate_struct_and_union.rs?q=function:generate_record>
    pub fn generate_record(&self, record: FfiRc<Record>) -> Result<ApiSnippets> {
        (self.codegen_functions().generate_record)(self, record)
    }

    /// Returns the Rust type kind of the given C++ type.
    ///
    /// This differs from `rs_type_kind_with_lifetime_elision` in that it replaces references
    /// with missing lifetimes with pointer types.
    pub fn rs_type_kind(&self, cc_type: CcType) -> Result<RsTypeKind> {
        self.rs_type_kind_with_lifetime_elision(cc_type, LifetimeOptions::default())
    }

    /// Returns the `RsTypeKind` of `field` for layout purposes, or an error if
    /// the field cannot be represented for layout and should be replaced with
    /// opaque padding bytes.
    ///
    /// See docs/design/struct_layout.md
    pub fn field_rs_type_kind_for_layout(
        &self,
        record: &Record,
        field: &Field,
    ) -> Result<RsTypeKind> {
        if field.is_no_unique_address() {
            bail!("`[[no_unique_address]]` attribute was present.");
        }
        let ir = self.ir();
        match field.unknown_attr() {
            Err(e) => bail!("{e}"),
            Ok(None) => (),
            Ok(Some(unknown_attr)) => {
                // Both the template definition and its instantiation should enable experimental
                // features.
                for target in self
                    .defining_target(record.id())
                    .as_ref()
                    .into_iter()
                    .chain([record.owning_target()])
                {
                    let enabled_features = ir.target_crubit_features(target);
                    ensure!(
                        enabled_features.contains(crubit_feature::CrubitFeature::Experimental),
                        "crubit.rs/errors/unknown_attribute: unknown field attributes are only \
                        supported with experimental features \
                        enabled on {target}\nUnknown attribute: {unknown_attr}`"
                    );
                }
            }
        }
        let mut type_kind = self.rs_type_kind_with_lifetime_elision(
            field.type_().clone(),
            LifetimeOptions { requires_layout_compatible: true, ..Default::default() },
        )?;
        type_kind.force_layout_compatible();

        if let RsTypeKind::Error { error, .. } = type_kind {
            return Err(error.clone());
        }

        if !type_kind.is_layout_compatible() {
            bail!(
                "crubit.rs/errors/bridge_field: '{}' is not layout-compatible between Rust and C++.",
                type_kind.display(self)
            )
        }

        if type_kind.has_elided_lifetime() {
            bail!(
                "Fields of type `{}` with an elided lifetime are not yet supported (b/576904034); \
                 annotate the struct with `$lifetime_params(\"a\")` and the field type with `$a` \
                 (or `$static`) from `//support:lifetime_annotations`",
                self.cc_type_debug_name(field.type_())
            );
        }

        // Field types are not lowered by `lifetime_defaults_transform`, so an explicit `$unknown`
        // would be emitted as an undeclared `'unknown`. Binding it as `'static` instead would let
        // safe code read a dangling view from a public field, so the field is left opaque.
        // `RsTypeKind::lifetimes` does not look into the arguments of a uniform-repr template such
        // as `std::optional`, so the C++ type is checked as well.
        if !record.lifetime_inputs().iter().any(|l| l.as_str() == "unknown")
            && (type_kind.lifetimes().any(|l| &*l.0 == "unknown")
                || record_type_mentions_unknown_lifetime(field.type_()))
        {
            bail!(
                "Fields of type `{}` with an `$unknown` lifetime are not supported; annotate the \
                 struct with `$lifetime_params(\"a\")` and the field type with `$a` (or `$static`)",
                self.cc_type_debug_name(field.type_())
            );
        }

        for target in
            self.defining_target(record.id()).as_ref().into_iter().chain([record.owning_target()])
        {
            let enabled_features = ir.target_crubit_features(target);
            let reasons = type_kind.missing_feature_descriptions_of_type(
                target,
                enabled_features,
                ir.current_target(),
            );
            ensure!(
                reasons.is_empty(),
                reasons.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
            );
        }

        Ok(type_kind)
    }

    /// Returns true if we should implement `Drop` (or `PinnedDrop`) for the record.
    ///
    /// This may differ from `record.should_implement_drop()` if the record only has
    /// layout-compatible fields, in which case we can let Rust drive the destruction
    /// instead of calling the C++ destructor, avoiding `ManuallyDrop` wrappers.
    pub fn record_should_implement_drop(&self, record: &Record) -> bool {
        match record.destructor() {
            ir::SpecialMemberFunc::Trivial => false,
            ir::SpecialMemberFunc::NontrivialUserDefined => true,
            ir::SpecialMemberFunc::NontrivialMembers => {
                for base in record.unambiguous_public_bases() {
                    let Ok(base_record) = self.find_decl::<FfiRc<Record>>(base.base_record_id())
                    else {
                        return true;
                    };
                    if !matches!(
                        base_record.destructor(),
                        ir::SpecialMemberFunc::Trivial | ir::SpecialMemberFunc::Unavailable
                    ) {
                        return true;
                    }
                }
                let mut nontrivial_fields_count = 0;
                for field in record.fields() {
                    let type_kind = match self.field_rs_type_kind_for_layout(record, field) {
                        Ok(type_kind) => type_kind,
                        Err(_) => {
                            // If the field cannot be represented for layout, it will be erased into
                            // padding bytes. If it needs destruction, Rust cannot run its
                            // destructor, so the record must implement
                            // Drop to invoke the C++ destructor.
                            if self
                                .rs_type_kind(field.type_().clone())
                                .is_ok_and(|t| !t.needs_destruction())
                            {
                                continue;
                            }
                            return true;
                        }
                    };
                    if type_kind.needs_destruction() {
                        nontrivial_fields_count += 1;
                    }
                }
                nontrivial_fields_count != 1
            }
            ir::SpecialMemberFunc::Unavailable => false,
        }
    }

    /// Returns true if an ItemId refers to a function that cannot receive bindings, because
    /// it is overloaded and ambiguous.
    ///
    /// This does not include functions that are overloaded, where all but one overload is
    /// deprecated.
    pub fn is_ambiguous_function(&self, function_id: &FunctionId, item_id: ir::ItemId) -> bool {
        match self.overload_sets().get(function_id) {
            None => false,
            Some(id) => *id != Some(item_id),
        }
    }

    /// Returns true if `func` has a conflicting mangled name.
    pub fn has_conflicting_mangled_name(&self, func: &ir::Func) -> bool {
        let conflicts_counter =
            self.mangled_name_counts().get(func.mangled_name()).copied().unwrap_or(0);
        conflicts_counter > 1
    }

    /// Returns the target that this item was defined in, if it was defined somewhere other than
    /// `owning_target()`. This may be `Some` for class template specializations and their member
    /// functions and is `None` otherwise.
    pub fn defining_target(&self, item_id: ir::ItemId) -> Option<ir::BazelLabel> {
        let item = self.find_untyped_decl(item_id);
        match item {
            ir::Item::Func(f) => {
                if let Some(parent_id) = f.enclosing_item_id() {
                    let parent = self.find_untyped_decl(parent_id);
                    if let ir::Item::Record(record) = parent {
                        return self.defining_target(record.id());
                    }
                }
                None
            }
            ir::Item::Record(r) => {
                r.template_specialization().as_ref().map(|ts| ts.defining_target().clone())
            }
            ir::Item::UnsupportedItem(ui) => ui.defining_target().cloned(),
            _ => None,
        }
    }

    /// The name of the item, readable by programmers.
    ///
    /// For example, `void Foo();` should have name `Foo`.
    pub fn debug_name(&self, item_id: ir::ItemId) -> Rc<str> {
        let item = self.find_untyped_decl(item_id);
        let (id, name): (ir::ItemId, Rc<str>) = match item {
            ir::Item::Func(f) => {
                let mut name = self.cc_namespace_qualifier_from_id(f.id()).format_for_cc_debug();
                let record_name = || -> Option<Rc<str>> {
                    if let Some(parent_id) = f.enclosing_item_id() {
                        match self.find_untyped_decl(parent_id) {
                            ir::Item::ExistingRustType(existing_rust_type) => {
                                Some(Rc::from(existing_rust_type.cc_name()))
                            }
                            ir::Item::Record(record) => Some(Rc::from(record.cc_name().as_str())),
                            ir::Item::IncompleteRecord(record) => {
                                Some(Rc::from(record.cc_name().as_str()))
                            }
                            _ => None,
                        }
                    } else {
                        None
                    }
                };
                match f.cc_name() {
                    ir::UnqualifiedIdentifier::Identifier(id) => {
                        name.push_str(id.as_str());
                    }
                    ir::UnqualifiedIdentifier::Operator(op) => {
                        name.push_str(&op.cc_name());
                    }
                    ir::UnqualifiedIdentifier::Destructor => {
                        name.push('~');
                        name.push_str(
                            &record_name().expect("destructor must be associated with a record"),
                        );
                    }
                    ir::UnqualifiedIdentifier::Constructor => {
                        name.push_str(
                            &record_name().expect("constructor must be associated with a record"),
                        );
                    }
                    ir::UnqualifiedIdentifier::ConversionOperator => {
                        name.push_str("operator [conversion]");
                    }
                }
                return intern!(self.interner(), "{name}");
            }
            ir::Item::Comment(c) => {
                return intern!(
                    self.interner(),
                    "<[internal] comment at {}>",
                    ir::DeclLocationOrUnknown(c.decl_loc())
                );
            }
            ir::Item::UseMod(u) => {
                return intern!(
                    self.interner(),
                    "<[internal] use mod {}::* = {}>",
                    u.mod_name(),
                    u.path()
                );
            }
            ir::Item::UnsupportedItem(ui) => return Rc::from(ui.name()),
            ir::Item::ExistingRustType(e) => (e.id(), Rc::from(e.cc_name())),
            ir::Item::Namespace(n) => (n.id(), Rc::from(n.cc_name().as_str())),
            ir::Item::IncompleteRecord(r) => (r.id(), Rc::from(r.cc_name().as_str())),
            ir::Item::Record(r) => (r.id(), Rc::from(r.cc_name().as_str())),
            ir::Item::Enum(e) => (e.id(), Rc::from(e.cc_name().as_str())),
            ir::Item::Constant(c) => (c.id(), Rc::from(c.cc_name().as_str())),
            ir::Item::GlobalVar(g) => (g.id(), Rc::from(g.cc_name().as_str())),
            ir::Item::TypeAlias(t) => (t.id(), Rc::from(t.cc_name().as_str())),
        };
        let qualifier = self.cc_namespace_qualifier_from_id(id).format_for_cc_debug();
        intern!(self.interner(), "{qualifier}{name}")
    }

    pub fn cc_type_debug_name(&self, cc_type: &CcType) -> String {
        let peel_constant_array = |mut cur: &ir::CcType| -> (String, String) {
            let mut dims = String::new();
            let mut any_array_const = false;
            while let ir::CcTypeVariant::ConstantArray(arr) = cur.variant() {
                any_array_const |= cur.is_const();
                write!(&mut dims, "[{}]", arr.num_elements()).unwrap();
                cur = arr.element_type();
            }
            let elem_name = self.cc_type_debug_name(cur);
            let prefix = if any_array_const && !elem_name.starts_with("const ") {
                format!("const {elem_name}")
            } else {
                elem_name
            };
            (prefix, dims)
        };

        let base_name = match cc_type.variant() {
            ir::CcTypeVariant::Primitive(p) => p.to_string(),
            ir::CcTypeVariant::Pointer(ptr) => {
                let ptr_str = match ptr.kind() {
                    ir::PointerTypeKind::LValueRef => "&",
                    ir::PointerTypeKind::RValueRef => "&&",
                    ir::PointerTypeKind::Nullable
                    | ir::PointerTypeKind::NonNull
                    | ir::PointerTypeKind::Owned => "*",
                };
                if matches!(ptr.pointee_type().variant(), ir::CcTypeVariant::ConstantArray(_)) {
                    let (mut prefix, dims) = peel_constant_array(ptr.pointee_type());
                    return if cc_type.is_const() {
                        write!(&mut prefix, " ({ptr_str} const){dims}").unwrap();
                        prefix
                    } else {
                        write!(&mut prefix, " ({ptr_str}){dims}").unwrap();
                        prefix
                    };
                }
                let pointee_name = self.cc_type_debug_name(ptr.pointee_type());
                format!("{pointee_name}{ptr_str}")
            }
            ir::CcTypeVariant::FuncPointer(_) => "function pointer".to_string(),
            ir::CcTypeVariant::Decl(id) => self.debug_name(*id).to_string(),
            ir::CcTypeVariant::Error(err) => format!("<error: {}>", err.error.message),
            ir::CcTypeVariant::ConstantArray(_) => {
                let (mut prefix, dims) = peel_constant_array(cc_type);
                prefix.push_str(&dims);
                prefix
            }
        };

        if cc_type.is_const() && !matches!(cc_type.variant(), ir::CcTypeVariant::ConstantArray(_)) {
            if matches!(cc_type.variant(), ir::CcTypeVariant::Pointer(_)) {
                format!("{} const", base_name)
            } else {
                format!("const {}", base_name)
            }
        } else {
            base_name
        }
    }

    pub fn new_unsupported_item(
        &self,
        item: &dyn GenericItem,
        path: Option<ir::UnsupportedItemPath>,
        error: Option<ir::FormattedError>,
        must_bind: bool,
    ) -> ir::UnsupportedItem {
        ir::UnsupportedItem::new_raw(
            &self.debug_name(item.id()),
            item.unique_name(),
            item.unsupported_kind(),
            item.id(),
            item.decl_loc().cloned(),
            self.defining_target(item.id()),
            must_bind,
            path,
            error,
        )
    }

    pub fn new_unsupported_item_with_static_message(
        &self,
        item: &dyn GenericItem,
        path: Option<ir::UnsupportedItemPath>,
        message: &'static str,
    ) -> ir::UnsupportedItem {
        let message = ir::FfiString::from(message);
        self.new_unsupported_item(
            item,
            path,
            Some(ir::FormattedError { fmt: message.clone(), message }),
            item.must_bind(),
        )
    }

    pub fn new_unsupported_item_with_cause(
        &self,
        item: &dyn GenericItem,
        path: Option<ir::UnsupportedItemPath>,
        cause: Error,
    ) -> ir::UnsupportedItem {
        let must_bind = item.must_bind() || error_report::is_fatal(&cause);
        let message = ir::FfiString::from(cause.to_string());
        let error = ir::FormattedError { fmt: message.clone(), message };
        self.interner().record_cause(item.id(), error.clone(), cause);
        self.new_unsupported_item(item, path, Some(error), must_bind)
    }

    pub fn error_item_name(&self, item_id: ir::ItemId) -> error_report::ItemName {
        let name = self.debug_name(item_id);
        let item = self.find_untyped_decl(item_id);
        error_report::ItemName {
            name,
            id: item.id().as_u64(),
            unique_name: item.unique_name().map(Rc::from),
            defining_target: self.defining_target(item.id()).map(|label| label.as_str().into()),
            source_loc: item
                .decl_loc()
                .and_then(|decl_loc| decl_loc.spelling())
                .map(|spelling| intern!(self.interner(), "{spelling}")),
        }
    }

    /// Returns a reference to `item_id` for the error report, for use when its lack of bindings
    /// causes an error in another item.
    ///
    /// Unlike in `error_item_name`, the defining target is always set if known: it is the target
    /// that defines the template for template instantiations, and the owning target otherwise.
    pub fn blocker(&self, item_id: ir::ItemId) -> error_report::Blocker {
        let item = self.find_untyped_decl(item_id);
        error_report::Blocker {
            name: Arc::from(&*self.debug_name(item_id)),
            unique_name: item.unique_name().map(Arc::from),
            defining_target: self
                .defining_target(item_id)
                .or_else(|| item.owning_target())
                .map(|label| label.as_str().into()),
        }
    }

    pub fn error_scope<'a>(&'a self, item_id: ir::ItemId) -> Option<error_report::ItemScope<'a>> {
        let item = self.find_untyped_decl(item_id);
        if matches!(item, ir::Item::Comment(_) | ir::Item::UseMod(_)) {
            None
        } else {
            Some(error_report::ItemScope::new(self.errors(), self.error_item_name(item_id)))
        }
    }

    pub fn assert_in_error_scope(&self, item_id: ir::ItemId) {
        self.errors().assert_in_item(self.error_item_name(item_id));
    }

    pub fn item_for_type<T>(&self, ty: &T) -> arc_anyhow::Result<&'db ir::Item>
    where
        T: ir::TypeWithDeclId + std::fmt::Debug,
    {
        if let Some(decl_id) = ty.decl_id() {
            Ok(self.find_untyped_decl(decl_id))
        } else {
            arc_anyhow::bail!("Type {:?} does not have an associated item.", ty)
        }
    }

    #[track_caller]
    pub fn find_decl<T>(&self, decl_id: ir::ItemId) -> arc_anyhow::Result<&'db T>
    where
        &'db T: TryFrom<&'db ir::Item>,
    {
        self.find_untyped_decl(decl_id).try_into().map_err(|_| {
            // Use the item's name, not `decl_id`: the ID is an AST node address, and this message
            // can reach the generated bindings and the error report.
            arc_anyhow::anyhow!(
                "`{}` doesn't refer to a {}",
                self.debug_name(decl_id),
                std::any::type_name::<T>()
            )
        })
    }

    #[track_caller]
    pub fn find_untyped_decl(&self, decl_id: ir::ItemId) -> &'db ir::Item {
        let Some(item) = self.ir().get_decl(decl_id) else {
            panic!("Couldn't find decl_id {decl_id:?} in the IR")
        };
        item
    }

    pub fn namespace_qualifier(
        &self,
        item: &dyn ir::GenericItem,
    ) -> code_gen_utils::NamespaceQualifier {
        self.namespace_qualifier_from_id(item.id())
    }

    /// Like `namespace_qualifier`, but for formatting the C++ name of `item`.
    ///
    /// The Rust module of a class template instantiation is either the namespace of the type alias
    /// that it is named after (see `Record::mangled_rs_name`), or `TEMPLATE_INSTANTIATIONS_MODULE`.
    /// But its C++ name is the fully-qualified name of the instantiation either way. So the
    /// namespaces are omitted for it, and for the items nested in it.
    pub fn cc_namespace_qualifier(
        &self,
        item: &dyn ir::GenericItem,
    ) -> code_gen_utils::NamespaceQualifier {
        self.cc_namespace_qualifier_from_id(item.id())
    }

    /// Like `cc_namespace_qualifier`, but takes the ID of the item.
    pub fn cc_namespace_qualifier_from_id(
        &self,
        item_id: ir::ItemId,
    ) -> code_gen_utils::NamespaceQualifier {
        let mut namespace_qualifier = self.namespace_qualifier_from_id(item_id);
        let mut id = Some(item_id);
        while let Some(current_id) = id {
            let current_item = self.find_untyped_decl(current_id);
            let is_renamed = matches!(
                current_item,
                ir::Item::Record(record) if record.mangled_rs_name().is_some()
            );
            if is_renamed || self::is_in_template_instantiations_module(current_item) {
                namespace_qualifier.namespaces.clear();
                break;
            }
            id = current_item.enclosing_item_id();
        }
        namespace_qualifier
    }

    #[track_caller]
    pub fn namespace_qualifier_from_id(
        &self,
        item_id: ir::ItemId,
    ) -> code_gen_utils::NamespaceQualifier {
        let mut namespaces = vec![];
        let mut nested_records = vec![];
        let mut outermost_item = self.find_untyped_decl(item_id);
        let mut enclosing_item_id = outermost_item.enclosing_item_id();
        while let Some(parent_id) = enclosing_item_id {
            outermost_item = self.find_untyped_decl(parent_id);
            match outermost_item {
                ir::Item::Namespace(ns) => {
                    namespaces.push(Rc::from(ns.rs_name().as_str()));
                    enclosing_item_id = ns.enclosing_item_id();
                }
                ir::Item::Record(parent_record) => {
                    assert!(
                        namespaces.is_empty(),
                        "Record was listed as the enclosing item for a namespace, this is a bug."
                    );
                    let module_name =
                        self.record_to_associated_module_name(parent_record.clone()).unwrap();
                    nested_records.push((
                        intern!(self.interner(), "{module_name}"),
                        Rc::from(parent_record.cc_name().as_str()),
                    ));
                    enclosing_item_id = parent_record.enclosing_item_id();
                }
                ir::Item::ExistingRustType(rust_type) => {
                    assert!(
                        namespaces.is_empty(),
                        "An existing rust type was listed as the enclosing item for a namespace, this is a bug."
                    );
                    nested_records
                        .push((Rc::from(rust_type.rs_name()), Rc::from(rust_type.cc_name())));
                    // The cc_name and rs_name are fully qualified already.
                    enclosing_item_id = None;
                }
                item => {
                    panic!("Expected namespace or parent record, found enclosing item: {item:#?}");
                }
            }
        }
        if self::is_in_template_instantiations_module(outermost_item) {
            namespaces.push(Rc::from(self::TEMPLATE_INSTANTIATIONS_MODULE));
        }
        namespaces.reverse();
        nested_records.reverse();
        let use_leading_colons =
            if let Some(target) = self.find_untyped_decl(item_id).owning_target() {
                self.ir()
                    .target_crubit_features(&target)
                    .contains(crubit_feature::CrubitFeature::LeadingColonsForCppType)
            } else {
                // We default to true here because the final change will always be to add `::` to
                // the beginning of the type.
                true
            };
        code_gen_utils::NamespaceQualifier { namespaces, nested_records, use_leading_colons }
    }

    /// Returns the name of the snake-cased module that exposes the given record's nested items.
    pub fn record_to_associated_module_name(
        &self,
        record: FfiRc<Record>,
    ) -> Result<proc_macro2::Ident> {
        let record_name: &str = record.rs_name().as_str();
        let snake_case_name = record_name.to_snake_case();
        // Add an `_items` suffix to distinguish the module name if the record name is already
        // snake-case, then distinguish by adding `_` suffixes until we find a name that is
        // not in use.
        let mut name = if snake_case_name == record_name {
            format!("{}_items", snake_case_name)
        } else {
            snake_case_name
        };

        let resolved_names = self.resolve_names(record.clone())?;
        let is_used = |n: &str| match resolved_names.get(n) {
            Some(ResolvedName::RecordNestedItems { parent_records_that_map_to_this_name }) => {
                !parent_records_that_map_to_this_name.contains(&record.id())
            }
            Some(_) => true,
            None => false,
        };
        if is_used(&name) {
            if !name.ends_with("_items") {
                name = format!("{}_items", name);
            }
            while is_used(&name) {
                name.push('_');
            }
        }
        Ok(make_rs_ident(&name))
    }
}

/// The module that contains the class template instantiations that have a mangled
/// `__CcTemplateInst...` name, so that they don't clutter the rest of the API. It sorts last in
/// rustdoc.
pub const TEMPLATE_INSTANTIATIONS_MODULE: &str = "zz_template_instantiations";

/// Whether `item` is a class template instantiation with a mangled name, which is placed in
/// `TEMPLATE_INSTANTIATIONS_MODULE` rather than at the top level.
pub fn is_in_template_instantiations_module(item: &ir::Item) -> bool {
    match item {
        ir::Item::Record(record) => {
            record.enclosing_item_id().is_none() && record.is_rs_name_mangled()
        }
        ir::Item::IncompleteRecord(record) => {
            record.enclosing_item_id().is_none()
                && record.rs_name().as_str().starts_with(ir::CC_TEMPLATE_INST_PREFIX)
        }
        _ => false,
    }
}

/// Returns whether `ty` writes `$unknown` on a record type or anywhere in a record's template
/// arguments, behind any number of pointers or arrays. `$unknown` written on a pointer or
/// reference level of `ty` itself is not counted, since `RsTypeKind` already carries that lifetime.
fn record_type_mentions_unknown_lifetime(ty: &CcType) -> bool {
    match ty.variant() {
        CcTypeVariant::Pointer(pty) => record_type_mentions_unknown_lifetime(pty.pointee_type()),
        CcTypeVariant::ConstantArray(arr) => {
            record_type_mentions_unknown_lifetime(arr.element_type())
        }
        CcTypeVariant::Decl(_) => cc_type_mentions_unknown_lifetime(ty),
        _ => false,
    }
}

/// Returns whether `$unknown` is written on a non-pointer level of `ty`, including in template
/// arguments. `$unknown` on a pointer or reference level is not counted: a field binds those as
/// raw pointers, which carry no lifetime.
fn cc_type_mentions_unknown_lifetime(ty: &CcType) -> bool {
    (!matches!(ty.variant(), CcTypeVariant::Pointer(_))
        && ty.explicit_lifetimes().iter().any(|l| l.as_str() == "unknown"))
        || match ty.variant() {
            CcTypeVariant::Pointer(pty) => cc_type_mentions_unknown_lifetime(pty.pointee_type()),
            CcTypeVariant::ConstantArray(arr) => {
                cc_type_mentions_unknown_lifetime(arr.element_type())
            }
            CcTypeVariant::FuncPointer(fp) => {
                fp.param_and_return_types().iter().any(cc_type_mentions_unknown_lifetime)
            }
            _ => false,
        }
        || ty.template_args().iter().any(cc_type_mentions_unknown_lifetime)
}
