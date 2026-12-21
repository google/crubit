// // Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use std::collections::BTreeMap;
use std::sync::LazyLock;

use arc_anyhow::Result;

use ffi_types::{FfiU8Slice, FfiU8SliceBox};
use ir::{
    self, Func, GenericItem, Item, LifetimeId, LifetimeName, Record, TreeIR, TypeWithDeclId, IR,
};

/// Generates `IR` from a header containing `header_source`.
pub fn ir_proto_from_cc(
    platform: multiplatform_testing::Platform,
    header_source: &str,
) -> Result<ir::ir_generated::IR> {
    ir_proto_from_cc_dependency(platform, header_source, "// empty header", None, false, false)
}

/// Generates `ir::ir_generated::IR` from a header containing `header_source` with source
/// annotations.
pub fn ir_proto_from_cc_annotated(
    platform: multiplatform_testing::Platform,
    header_source: &str,
) -> Result<ir::ir_generated::IR> {
    ir_proto_from_cc_dependency(platform, header_source, "// empty header", None, true, false)
}

/// Prepends definitions for lifetime annotation macros to the code.
pub fn with_lifetime_macros(source: &str) -> String {
    let mut result = String::from(
        r#"
    #define $(l) [[clang::annotate_type("lifetime", #l)]]
    "#,
    );
    for l in 'a'..='z' {
        result.push_str(&format!("#define ${} $({})\n", l, l));
    }
    result.push_str("#define $static $(static)\n");
    result.push_str(source);
    result
}

pub fn with_full_lifetime_macros() -> String {
    // TODO: b/454627672 - it's not immediately clear why test_impl_clone_that_propagates_lifetime
    // fails when these additional macros are defined.
    let mut result = String::from(
        r#"
    #define $(l) [[clang::annotate_type("lifetime", #l)]]
    #define LIFETIME_PARAMS(...) [[clang::annotate("lifetime_params", __VA_ARGS__)]]
    #define MEMBER_LIFETIMES(...) [[clang::annotate("member_lifetimes", __VA_ARGS__)]]
    "#,
    );
    for l in 'a'..='z' {
        result.push_str(&format!("#define ${} $({})\n", l, l));
    }
    result.push_str("#define $static $(static)\n");
    result.push_str("#define $unknown $(unknown)\n");
    result.push_str("#define $solo $(solo)\n");
    result.push_str("#define $invalidates [[clang::annotate_type(\"lifetime_invalidates\")]]\n");
    result.push_str(
        "#define $invalidates_in(l) [[clang::annotate_type(\"lifetime_invalidates\", #l)]]\n",
    );
    result.push_str(
        "#define $lifetime_param(...) [[clang::annotate(\"lifetime_params\", __VA_ARGS__)]]\n",
    );
    result
}

/// Name of the current target used by `ir_from_cc` and `ir_from_cc_dependency`.
pub const TESTING_TARGET: &str = "//test:testing_target";
static TESTING_FEATURES: LazyLock<flagset::FlagSet<crubit_feature::CrubitFeature>> =
    LazyLock::new(|| {
        crubit_feature::CrubitFeature::Experimental
            | crubit_feature::CrubitFeature::ForwardDeclarations
            | crubit_feature::CrubitFeature::Types
            | crubit_feature::CrubitFeature::Supported
            | crubit_feature::CrubitFeature::TemplateInstantiation
            | crubit_feature::CrubitFeature::OoCasting
            | crubit_feature::CrubitFeature::ImplCxxExternType
    });

/// Update the IR to have common test-only items.
///
/// This provides one place to update the IR that affects both
/// `make_ir_from_items` and `ir_from_cc_dependency`.
fn update_test_ir(ir: &mut IR, extra_features: Option<&str>) {
    *ir.target_crubit_features_mut(&ir.current_target().clone()) = *TESTING_FEATURES;
    *ir.target_crubit_features_mut(&ir::BazelLabel::from(DEPENDENCY_TARGET)) = *TESTING_FEATURES;
    if let Some(s) = extra_features {
        let mut extra = flagset::FlagSet::default();
        for part in s.split(',').filter(|part| !part.is_empty()) {
            extra |= crubit_feature::named_features(part.as_bytes())
                .unwrap_or_else(|| panic!("Unknown Crubit feature: {part:?}"));
        }
        for target in [ir.current_target().clone(), ir::BazelLabel::from(DEPENDENCY_TARGET)] {
            let features = ir.target_crubit_features_mut(&target);
            *features = crubit_feature::SerializedCrubitFeatures::resolved(*features | extra).0;
        }
    }
}

/// Create a testing `IR` instance from given items, using mock values for other fields.
pub fn make_ir_from_items(items: &[Item]) -> IR {
    let current_target = ir::BazelLabel::from(TESTING_TARGET);
    let mut top_level_items: BTreeMap<ir::BazelLabel, Vec<Item>> = BTreeMap::new();
    for item in items {
        if item.enclosing_item_id().is_none() {
            let target = item.owning_target().unwrap_or_else(|| current_target.clone());
            top_level_items.entry(target).or_default().push(item.clone());
        }
    }
    let mut ir = ir::make_ir(TreeIR {
        public_headers: vec![],
        current_target,
        crate_root_path: None,
        crubit_features: BTreeMap::new(),
        crate_names: BTreeMap::new(),
        unstable_rust_features: vec![],
        reexported_namespaces: vec![],
        top_level_items,
    });
    update_test_ir(&mut ir, None);
    ir
}

/// Target of the dependency used by `ir_from_cc_dependency`.
/// Needs to be kept in sync with `kDependencyTarget` in `ir_from_cc_dependency.h`.
pub const DEPENDENCY_TARGET: &str = "//test:dependency";

/// Generates `IR` from a header that depends on another header.
///
/// `header_source` of the header will be updated to contain the `#include` line
/// for the header with `dependency_header_source`. The name of the dependency
/// target is exposed as `DEPENDENCY_TARGET`.
/// `extra_features` is an optional comma-separated list of Crubit feature names.
pub fn ir_proto_from_cc_dependency(
    platform: multiplatform_testing::Platform,
    header_source: &str,
    dependency_header_source: &str,
    extra_features: Option<&str>,
    kythe_annotations: bool,
    carcinize: bool,
) -> Result<ir::ir_generated::IR> {
    ir_proto_from_cc_dependency_impl(
        platform,
        header_source,
        dependency_header_source,
        extra_features,
        kythe_annotations,
        carcinize,
        /* lazy_import_alien_decls= */ false,
        /* check_importer_invariants= */ false,
    )
}

/// Like `ir_proto_from_cc_dependency`, but with `--lazy_import_alien_decls`
/// enabled, i.e. declarations from `DEPENDENCY_TARGET` are only imported when
/// referenced (transitively) from the current target. Also enables
/// `--check_importer_invariants` to verify the lazy import bookkeeping.
/// `extra_features` is an optional comma-separated list of Crubit feature names.
pub fn ir_proto_from_cc_dependency_with_lazy_import(
    platform: multiplatform_testing::Platform,
    header_source: &str,
    dependency_header_source: &str,
    extra_features: Option<&str>,
) -> Result<ir::ir_generated::IR> {
    ir_proto_from_cc_dependency_impl(
        platform,
        header_source,
        dependency_header_source,
        extra_features,
        /* kythe_annotations= */ false,
        /* carcinize= */ false,
        /* lazy_import_alien_decls= */ true,
        /* check_importer_invariants= */ true,
    )
}

fn ir_proto_from_cc_dependency_impl(
    platform: multiplatform_testing::Platform,
    header_source: &str,
    dependency_header_source: &str,
    extra_features: Option<&str>,
    kythe_annotations: bool,
    carcinize: bool,
    lazy_import_alien_decls: bool,
    check_importer_invariants: bool,
) -> Result<ir::ir_generated::IR> {
    const DEPENDENCY_HEADER_NAME: &str = "test/dependency_header.h";

    unsafe extern "C" {
        fn ir_from_cc_dependency(
            target_triple: FfiU8Slice,
            header_source: FfiU8Slice,
            dependency_header_source: FfiU8Slice,
            extra_features: FfiU8Slice,
            kythe_annotations: bool,
            carcinize: bool,
            lazy_import_alien_decls: bool,
            check_importer_invariants: bool,
            out_ir: *mut ir::ir_generated::IR,
            out_error: *mut FfiU8SliceBox,
        ) -> bool;
    }

    let header_source_with_include =
        format!("#include \"{}\"\n\n{}", DEPENDENCY_HEADER_NAME, header_source);
    let mut out_ir = std::mem::MaybeUninit::uninit();
    let mut out_error = std::mem::MaybeUninit::uninit();
    // SAFETY:
    // - All `FfiU8Slice` arguments borrow live slices (`platform.target_triple()`,
    //   `header_source_with_include`, `dependency_header_source`, and `extra_features`) that
    //   remain valid and unmodified for the duration of the call; `ir_from_cc_dependency` does
    //   not retain any of these pointers after returning.
    // - `out_ir.as_mut_ptr()` and `out_error.as_mut_ptr()` are non-null, properly aligned,
    //   non-aliasing pointers to writable stack storage valid for the duration of the call.
    // - `ir_from_cc_dependency` initializes `out_ir` if and only if it returns `true`, and
    //   initializes `out_error` (via `AllocFfiU8SliceBox`) if and only if it returns `false`.
    let success = unsafe {
        ir_from_cc_dependency(
            FfiU8Slice::from_slice(platform.target_triple().as_ref()),
            FfiU8Slice::from_slice(header_source_with_include.as_bytes()),
            FfiU8Slice::from_slice(dependency_header_source.as_bytes()),
            FfiU8Slice::from_slice(extra_features.unwrap_or_default().as_bytes()),
            kythe_annotations,
            carcinize,
            lazy_import_alien_decls,
            check_importer_invariants,
            out_ir.as_mut_ptr(),
            out_error.as_mut_ptr(),
        )
    };

    if !success {
        // SAFETY: `ir_from_cc_dependency` returned `false`, so it initialized `out_error` with a
        // valid `FfiU8SliceBox` allocated by `AllocFfiU8SliceBox`, and `out_error` has not been
        // read or dropped since.
        let out_error = unsafe { out_error.assume_init() };
        let err_slice = out_error.into_boxed_slice();
        let err_str = String::from_utf8_lossy(&err_slice).into_owned();
        arc_anyhow::bail!("IrFromCc reported an error: {}", err_str);
    }

    // SAFETY: `ir_from_cc_dependency` returned `true`, so it initialized `out_ir` with a valid
    // `ir::ir_generated::IR`, and `out_ir` has not been read or dropped since.
    let ir_proto = unsafe { out_ir.assume_init() };
    Ok(ir_proto)
}

pub fn make_test_ir(proto: &ir::ir_generated::IR) -> Result<IR> {
    make_test_ir_dependency(proto, None)
}

/// Converts `proto` to `IR` and applies standard test features.
/// `extra_features` is an optional comma-separated list of Crubit feature names.
pub fn make_test_ir_dependency(
    proto: &ir::ir_generated::IR,
    extra_features: Option<&str>,
) -> Result<IR> {
    let mut ir = ir::proto_to_ir(proto)?;
    update_test_ir(&mut ir, extra_features);
    Ok(ir)
}

pub fn retrieve_lifetime_param_id(names: &[LifetimeName], name: &str) -> LifetimeId {
    for param in names {
        if param.name() == name {
            return param.id();
        }
    }
    panic!("Didn't find lifetime param with name {}", name);
}

/// Retrieves the function with the given name.
/// Panics if no such function could be found.
pub fn retrieve_func<'a>(ir: &'a IR, name: &str) -> &'a Func {
    for func in ir.functions() {
        if *func.rs_name() == name {
            return func;
        }
    }
    panic!("Didn't find function with name {}", name);
}

/// Retrieves the `Record` with the given name.
/// Panics if no such record could be found.
pub fn retrieve_record<'a>(ir: &'a IR, cc_name: &str) -> &'a Record {
    for record in ir.records() {
        if record.cc_name() == cc_name {
            return record;
        }
    }
    panic!("Didn't find record with cc_name {}", cc_name);
}

/// Retrieves the `Record` underlying the type alias with the given name.
/// Panics if no such type alias could be found or it did not refer to a record.
pub fn retrieve_type_alias_record<'a>(ir: &'a IR, cc_name: &str) -> &'a Record {
    for type_alias in ir.type_aliases() {
        if type_alias.cc_name().as_str() == cc_name {
            let Some(item_id) = type_alias.underlying_type().decl_id() else {
                panic!("Type alias with cc_name {cc_name} has an underlying type with no ItemId");
            };
            let Some(Item::Record(record)) = ir.get_decl(item_id) else {
                panic!("Type alias with cc_name {cc_name} underlying type not found or is not a record");
            };
            return record;
        }
    }

    panic!("Didn't find type alias with cc_name {}", cc_name);
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_anyhow::Result;
    use crubit_feature::CrubitFeature;
    use googletest::{expect_eq, expect_true, gtest};
    use ir::Identifier;
    use multiplatform_testing::Platform;

    #[gtest]
    fn test_features_ir_from_cc() -> Result<()> {
        let proto = ir_proto_from_cc(multiplatform_testing::Platform::X86Linux, "")?;
        let ir = make_test_ir(&proto)?;
        let enabled_features = ir.target_crubit_features(&ir::BazelLabel::from(TESTING_TARGET));
        expect_eq!(
            enabled_features,
            CrubitFeature::Experimental
                | CrubitFeature::ForwardDeclarations
                | CrubitFeature::Types
                | CrubitFeature::Supported
                | CrubitFeature::TemplateInstantiation
                | CrubitFeature::OoCasting
                | CrubitFeature::ImplCxxExternType
        );
        Ok(())
    }
    #[gtest]
    fn test_features_ir_from_items() -> Result<()> {
        let ir = make_ir_from_items(&[]);
        let enabled_features = ir.target_crubit_features(&ir::BazelLabel::from(TESTING_TARGET));
        expect_eq!(
            enabled_features,
            CrubitFeature::Experimental
                | CrubitFeature::ForwardDeclarations
                | CrubitFeature::Types
                | CrubitFeature::Supported
                | CrubitFeature::TemplateInstantiation
                | CrubitFeature::OoCasting
                | CrubitFeature::ImplCxxExternType
        );
        Ok(())
    }
    #[gtest]
    #[should_panic(expected = "Duplicate decl_id found in")]
    fn test_duplicate_decl_ids_err() {
        let proto = ir_proto_from_cc(Platform::X86Linux, "struct R1 {};").unwrap();
        let ir = make_test_ir(&proto).unwrap();
        let r1 = retrieve_record(&ir, "R1").clone();
        let mut r2 = r1.clone();
        r2.set_rs_name(Identifier::new("R2"));
        let _ = make_ir_from_items(&[Item::Record(ir::Rc::new(r1)), Item::Record(ir::Rc::new(r2))]);
    }

    #[gtest]
    fn test_in_memory_ffi_ir_from_cc() {
        unsafe extern "C" {
            fn crubit_test_make_ffi_ir() -> ir::ir_generated::IR;
        }
        let ir_proto = unsafe { crubit_test_make_ffi_ir() };
        assert_eq!(ir_proto.current_target(), &ir::BazelLabel::from("//test:target"));
        assert_eq!(ir_proto.public_headers().len(), 2);
        assert_eq!(ir_proto.public_headers()[0].name(), "foo.h");
        assert_eq!(ir_proto.public_headers()[1].name(), "bar.h");
        let top_level_items: Vec<_> = ir_proto.top_level_items().iter().collect();
        assert_eq!(top_level_items.len(), 1);
        assert_eq!(top_level_items[0].0.as_str(), "//test:target");
        assert_eq!(top_level_items[0].1.len(), 1);
        let item = &top_level_items[0].1[0];
        let ir::ir_generated::Item::Func(func) = item else {
            panic!("Expected Func item");
        };
        expect_eq!(func.id(), ir::ItemId::new_for_testing(42));
        expect_true!(func.is_inline());
        expect_eq!(func.unique_name.as_str(), "c:@F@root_node");
        let ir::ir_generated::UnqualifiedIdentifier::Operator(op) = func.rs_name() else {
            panic!("Expected Operator identifier");
        };
        expect_eq!(op.name(), "+=");
    }

    /// Tests C++-side comma splitting of `extra_features` in `ir_from_cc_dependency.cc`
    /// (ignoring empty segments).
    #[gtest]
    fn test_ir_proto_from_cc_dependency_multiple_extra_features() -> Result<()> {
        let proto = ir_proto_from_cc_dependency(
            Platform::X86Linux,
            "",
            "",
            Some(",assume_lifetimes,,macro_constants,"),
            /* kythe_annotations= */ false,
            /* carcinize= */ false,
        )?;
        let testing_target = ir::BazelLabel::from(TESTING_TARGET);
        let dependency_target = ir::BazelLabel::from(DEPENDENCY_TARGET);
        let proto_features = |target: &ir::BazelLabel| -> Vec<&str> {
            proto
                .crubit_features()
                .iter()
                .find(|(t, _)| *t == target)
                .expect("target missing from proto.crubit_features()")
                .1
                .iter()
                .map(|s| s.as_str())
                .collect()
        };
        expect_eq!(
            proto_features(&testing_target),
            vec!["assume_lifetimes", "macro_constants", "supported"]
        );
        expect_eq!(
            proto_features(&dependency_target),
            vec!["assume_lifetimes", "macro_constants", "supported"]
        );
        Ok(())
    }

    /// Tests Rust-side comma splitting of `extra_features` in `update_test_ir`
    /// (ignoring empty segments), independent of C++-side `proto.crubit_features()`.
    #[gtest]
    fn test_make_test_ir_dependency_multiple_extra_features() -> Result<()> {
        let proto = ir_proto_from_cc(Platform::X86Linux, "")?;
        let ir = make_test_ir_dependency(&proto, Some(",assume_lifetimes,,macro_constants,"))?;
        for target in
            [ir::BazelLabel::from(TESTING_TARGET), ir::BazelLabel::from(DEPENDENCY_TARGET)]
        {
            let enabled_features = ir.target_crubit_features(&target);
            expect_true!(enabled_features.contains(CrubitFeature::AssumeLifetimes));
            expect_true!(enabled_features.contains(CrubitFeature::MacroConstants));
        }
        Ok(())
    }

    #[gtest]
    fn test_ir_proto_from_cc_invalid_header_returns_err() {
        let err = ir_proto_from_cc(Platform::X86Linux, "this is not valid C++").unwrap_err();
        expect_true!(
            err.to_string().contains("IrFromCc reported an error:"),
            "unexpected error: {err}"
        );
    }
}
