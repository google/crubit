// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(rustc_private)]
#![deny(rustc::internal)]

extern crate rustc_middle;
extern crate rustc_span;

use anyhow::Result;
use crubit_attr::{get_attrs, CrubitAttrs};
use googletest::{gtest, verify_eq, verify_true, GoogleTestSupport as _};
use run_compiler_test_support::{find_def_id_by_name, run_compiler_for_testing};
use rustc_middle::ty::TyCtxt;
use rustc_span::symbol::Symbol;

fn attrs_for_named_def(tcx: TyCtxt, name: &str) -> Result<CrubitAttrs> {
    get_attrs(tcx, find_def_id_by_name(tcx, name).into())
}

#[gtest]
fn test_bridged_type() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type=CppType")]
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: include_path=crubit/cpp_type.h")]
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: rust_to_cpp_converter=rust_to_cpp")]
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_to_rust_converter=cpp_to_rust")]
            pub struct SomeStruct;
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let attrs = attrs_for_named_def(tcx, "SomeStruct").unwrap();

        let mut expected_attrs = CrubitAttrs::default();
        expected_attrs.cpp_type = Some(Symbol::intern("CppType"));
        expected_attrs.include_paths = vec![Symbol::intern("crubit/cpp_type.h")];
        expected_attrs.cpp_to_rust_converter = Some(Symbol::intern("cpp_to_rust"));
        expected_attrs.rust_to_cpp_converter = Some(Symbol::intern("rust_to_cpp"));

        verify_eq!(attrs, expected_attrs)?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_missing() -> googletest::Result<()> {
    let test_src = r#"
            pub struct SomeStruct;
        "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let attr = attrs_for_named_def(tcx, "SomeStruct").unwrap();
        verify_eq!(attr, CrubitAttrs::default())?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_cpp_type() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type=A C++ Type")]
            pub struct SomeStruct;
        "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let attr = attrs_for_named_def(tcx, "SomeStruct").unwrap();
        verify_eq!(attr.cpp_type.unwrap(), Symbol::intern("A C++ Type"))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_cpp_name() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_name=Create")]
            pub fn new() -> i32 { 0 }
        "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let attr = attrs_for_named_def(tcx, "new").unwrap();
        verify_eq!(attr.cpp_name.unwrap(), Symbol::intern("Create"))?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_cpp_name_multi() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_name=Create")]
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_name=Create")]
            pub fn new() -> i32 { 0 }
        "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let attr = attrs_for_named_def(tcx, "new");
        verify_true!(attr.is_err())?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_cpp_type_multi() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type=X")]
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type=X")]
            pub struct SomeStruct;
        "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let attr = attrs_for_named_def(tcx, "SomeStruct");
        verify_true!(attr.is_err())?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_include_path_multi() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type=CppType")]
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: include_path=crubit/cpp_type1.h")]
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: include_path=crubit/cpp_type2.h")]
            pub struct SomeStruct;
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let attrs = attrs_for_named_def(tcx, "SomeStruct").unwrap();

        let mut expected_attrs = CrubitAttrs::default();
        expected_attrs.cpp_type = Some(Symbol::intern("CppType"));
        expected_attrs.include_paths =
            vec![Symbol::intern("crubit/cpp_type1.h"), Symbol::intern("crubit/cpp_type2.h")];

        verify_eq!(attrs, expected_attrs)?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_cpp_thread_safe() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_thread_safe=")]
            pub struct SomeStruct;
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let attrs = attrs_for_named_def(tcx, "SomeStruct").unwrap();

        let mut expected_attrs = CrubitAttrs::default();
        expected_attrs.cpp_thread_safe = true;

        verify_eq!(attrs, expected_attrs)?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_do_not_bind() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: do_not_bind=")]
            pub fn foo() {}
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let attrs = attrs_for_named_def(tcx, "foo").unwrap();
        let mut expected_attrs = CrubitAttrs::default();
        expected_attrs.do_not_bind = true;
        verify_eq!(attrs, expected_attrs)?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_do_not_bind_invalid_on_struct() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: do_not_bind=")]
            pub struct SomeStruct;
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let err = attrs_for_named_def(tcx, "SomeStruct").unwrap_err();
        verify_eq!(
            err.to_string(),
            "`do_not_bind` is explicitly only permitted on functions and methods"
        )?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_field_drop_order_does_not_matter() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: field_drop_order_does_not_matter=")]
            pub struct SomeStruct;
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let attrs = attrs_for_named_def(tcx, "SomeStruct").unwrap();
        let mut expected_attrs = CrubitAttrs::default();
        expected_attrs.field_drop_order_does_not_matter = true;
        verify_eq!(attrs, expected_attrs)?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_field_drop_order_does_not_matter_invalid_on_fn() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: field_drop_order_does_not_matter=")]
            pub fn foo() {}
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let err = attrs_for_named_def(tcx, "foo").unwrap_err();
        verify_eq!(
            err.to_string(),
            "`field_drop_order_does_not_matter` is only permitted on structs"
        )?;

        Ok(())
    })?;

    Ok(())
}
#[gtest]
fn test_cpp_smf_attributes() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type=CppType")]
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_move_constructible=")]
            pub struct SomeStruct;
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let attrs = attrs_for_named_def(tcx, "SomeStruct").unwrap();
        let expected_attrs = CrubitAttrs {
            cpp_type: Some(Symbol::intern("CppType")),
            cpp_move_constructible: true,
            ..Default::default()
        };
        verify_eq!(attrs, expected_attrs)?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_allow_unbindable_type() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: allow_unbindable_type=")]
            pub struct SomeStruct;

            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: allow_unbindable_type=")]
            pub enum SomeEnum {}

            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: allow_unbindable_type=")]
            pub union SomeUnion {
                pub a: i32,
            }
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        for name in ["SomeStruct", "SomeEnum", "SomeUnion"] {
            let attrs = attrs_for_named_def(tcx, name).unwrap();
            let mut expected_attrs = CrubitAttrs::default();
            expected_attrs.allow_unbindable_type = true;
            verify_eq!(attrs, expected_attrs)
                .with_failure_message(|| format!("Failed for {name}"))?;
        }

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_allow_unbindable_type_invalid_on_type_alias() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: allow_unbindable_type=")]
            pub type SomeType = i32;
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let err = attrs_for_named_def(tcx, "SomeType").unwrap_err();
        verify_eq!(
            err.to_string(),
            "`allow_unbindable_type` is only permitted on structs, enums, and unions"
        )?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_allow_unbindable_type_invalid_on_fn() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: allow_unbindable_type=")]
            pub fn foo() {}
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let err = attrs_for_named_def(tcx, "foo").unwrap_err();
        verify_eq!(
            err.to_string(),
            "`allow_unbindable_type` is only permitted on structs, enums, and unions"
        )?;

        Ok(())
    })?;

    Ok(())
}

#[gtest]
fn test_derive_rust_movable() -> googletest::Result<()> {
    let test_src = r#"
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: cpp_type=CppWrapper<{T}>")]
            #[cfg_attr(not(doc), doc="CRUBIT_ANNOTATE: derive_rust_movable=")]
            pub struct RustMovableWrapper<T>(core::marker::PhantomData<T>);
    "#;
    run_compiler_for_testing(test_src, |tcx| -> googletest::Result<()> {
        let attrs = attrs_for_named_def(tcx, "RustMovableWrapper").unwrap();
        verify_eq!(
            attrs,
            CrubitAttrs {
                cpp_type: Some(Symbol::intern("CppWrapper<{T}>")),
                derive_rust_movable: true,
                ..Default::default()
            }
        )?;

        Ok(())
    })?;

    Ok(())
}
