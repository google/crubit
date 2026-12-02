// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#![feature(rustc_private)]
#![feature(proc_macro_hygiene)]
#![feature(cfg_accessible)]

extern crate rustc_driver;

use arc_anyhow::{bail, Result};
use cmdline::Cmdline;
use cpp_api_from_rust_lib::run_with_cmdline_args;
use external_binaries::{CLANG_FORMAT_EXE_PATH, RUSTFMT_EXE_PATH};
use googletest::matchers::{contains_substring, eq, not, starts_with};
use googletest::{expect_that, gtest};
use regex::{Regex, RegexBuilder};
use run_compiler_test_support::{setup_rustc_target_for_testing, sysroot_path};
use std::path::PathBuf;
use tempfile::{tempdir, TempDir};

fn run_rustc(args: &[String]) -> Result<()> {
    struct Callbacks;
    impl rustc_driver::Callbacks for Callbacks {}
    match rustc_driver::catch_fatal_errors(|| {
        #[cfg_accessible(rustc_driver::run_compiler)]
        rustc_driver::run_compiler(args, &mut Callbacks);
        #[cfg_accessible(rustc_driver::compiler_entrypoint)]
        rustc_driver::compiler_entrypoint(args, &mut Callbacks);
    }) {
        Ok(()) => Ok(()),
        Err(_) => bail!("Errors reported by Rust compiler."),
    }
}

/// Test data builder (see also
/// https://testing.googleblog.com/2018/02/testing-on-toilet-cleanly-create-test.html).
struct TestArgs {
    rs_input: Option<String>,
    h_path: Option<String>,
    error_report_out: Option<String>,
    extra_crubit_args: Vec<String>,

    /// Arg for the following `rustc` flag: `--codegen=panic=<arg>`.
    panic_mechanism: String,

    /// Other `rustc` flags.
    extra_rustc_args: Vec<String>,

    tempdir: TempDir,
    include_guard: Option<String>,
    target: Option<String>,
}

/// Result of `TestArgs::run` that helps tests access test outputs (e.g. the
/// internally generated `h_path` and/or `rs_input_path`).
#[derive(Debug)]
struct TestResult {
    h_path: PathBuf,
    rs_path: PathBuf,
    error_report_out_path: Option<PathBuf>,
}

impl TestArgs {
    fn default_args() -> Result<Self> {
        Ok(Self {
            rs_input: None,
            h_path: None,
            error_report_out: None,
            extra_crubit_args: vec![],
            panic_mechanism: "abort".to_string(),
            extra_rustc_args: vec![],
            tempdir: tempdir()?,
            include_guard: None,
            target: None,
        })
    }

    /// Use the specified `h_path` rather than auto-generating one in
    /// `self`-managed temporary directory.
    fn with_h_path(mut self, h_path: &str) -> Self {
        self.h_path = Some(h_path.to_string());
        self
    }

    /// Specify the path to the error report output file.
    fn with_error_report_out(mut self, error_report_out: &str) -> Self {
        self.error_report_out = Some(error_report_out.to_string());
        self
    }

    /// Specify the test Rust input.
    fn with_rs_input(mut self, rs_input: &str) -> Self {
        self.rs_input = Some(rs_input.to_string());
        self
    }

    /// Overrides `--codegen=panic=abort` with the specified
    /// `panic_mechanism`.
    fn with_panic_mechanism(mut self, panic_mechanism: &str) -> Self {
        self.panic_mechanism = panic_mechanism.to_string();
        self
    }

    /// Appends `extra_rustc_args` at the end of the cmdline (i.e. as
    /// additional rustc args, in addition to `--sysroot`,
    /// `--crate-type=...`, etc.).
    fn with_extra_rustc_args(mut self, extra_rustc_args: &[&str]) -> Self {
        self.extra_rustc_args = extra_rustc_args.iter().map(|t| t.to_string()).collect();
        self
    }

    /// Appends `extra_crubit_args` before the first `--`.
    fn with_extra_crubit_args(mut self, extra_crubit_args: &[&str]) -> Self {
        self.extra_crubit_args = extra_crubit_args.iter().map(|t| t.to_string()).collect();
        self
    }

    fn with_include_guard(mut self, include_guard: &str) -> Self {
        self.include_guard = Some(include_guard.to_string());
        self
    }

    fn with_target(mut self, target: &str) -> Self {
        self.target = Some(target.to_string());
        self
    }

    /// Invokes `cpp_api_from_rust_lib::run_with_cmdline_args` with default
    /// `test_crate.rs` input (and with other default args + args gathered by
    /// `self`).
    ///
    /// Returns the path to the `h_out` file.  The file's lifetime is the
    /// same as `&self`.
    fn run(&self) -> Result<TestResult> {
        let h_path = match self.h_path.as_ref() {
            None => self.tempdir.path().join("test_crate_cc_api.h"),
            Some(s) => PathBuf::from(s),
        };

        let rs_path = self.tempdir.path().join("test_crate_cc_api_impl.rs");

        let rs_input_path = self.tempdir.path().join("test_crate.rs");
        let rs_input = if let Some(rs_input) = &self.rs_input {
            rs_input
        } else {
            r#" pub mod public_module {
                    pub fn public_function() {
                        private_function()
                    }

                    fn private_function() {}
                }
            "#
        };
        std::fs::write(&rs_input_path, rs_input)?;

        let mut args = vec![
            "cc_bindings_from_rs_unittest_executable".to_string(),
            format!("--h-out={}", h_path.display()),
            format!("--rs-out={}", rs_path.display()),
            "--crubit-support-path-format=<crubit/support/{header}>".to_string(),
            format!("--clang-format-exe-path={CLANG_FORMAT_EXE_PATH}"),
            format!("--rustfmt-exe-path={RUSTFMT_EXE_PATH}"),
        ];

        let mut error_report_out_path = None;
        if let Some(error_report_out) = self.error_report_out.as_ref() {
            error_report_out_path = Some(self.tempdir.path().join(error_report_out));
            args.push(format!(
                "--error-report-out={}",
                error_report_out_path.as_ref().unwrap().display()
            ));
        }

        if let Some(include_guard) = &self.include_guard {
            args.push(format!("--h-out-include-guard={include_guard}"));
        }

        args.extend(self.extra_crubit_args.iter().cloned());

        let target =
            self.target.clone().or_else(|| setup_rustc_target_for_testing(self.tempdir.path()));

        let mut extern_args = vec![];
        if self.target.is_some() {
            let std_rs_path = self.tempdir.path().join("std.rs");
            std::fs::write(
                &std_rs_path,
                r#"
                #![allow(internal_features)]
                #![feature(no_core, lang_items, compiler_builtins)]
                #![no_core]
                #![compiler_builtins]

                #[lang = "pointee_sized"]
                pub trait PointeeSized {}

                #[lang = "meta_sized"]
                pub trait MetaSized: PointeeSized {}

                #[lang = "sized"]
                pub trait Sized: MetaSized {}

                #[lang = "copy"]
                pub trait Copy {}

                pub mod prelude {
                    pub mod rust_2015 {}
                    pub mod rust_2018 {}
                    pub mod rust_2021 {}
                    pub mod rust_2024 {}
                    pub mod v1 {}
                }
                "#,
            )?;
            let std_rmeta_path = self.tempdir.path().join("libstd.rmeta");
            let mut std_rustc_args = vec![
                "rustc".to_string(),
                format!("--codegen=panic={}", &self.panic_mechanism),
                "--crate-name=std".to_string(),
                "--crate-type=lib".to_string(),
                "--emit=metadata".to_string(),
                "-o".to_string(),
                std_rmeta_path.display().to_string(),
                "-Zunstable-options".to_string(),
                std_rs_path.display().to_string(),
            ];
            if let Some(target) = &target {
                std_rustc_args.push(format!("--target={}", target));
            }
            std_rustc_args.extend(self.extra_rustc_args.iter().cloned());
            run_rustc(&std_rustc_args)?;
            extern_args.push(format!("--extern=std={}", std_rmeta_path.display()));
            extern_args.push(format!("-L{}", self.tempdir.path().display()));
        }

        let rmeta_path = self.tempdir.path().join("libtest_crate.rmeta");
        let mut rustc_args = vec![
            "rustc".to_string(),
            format!("--codegen=panic={}", &self.panic_mechanism),
            "--crate-type=lib".to_string(),
            "--emit=metadata".to_string(),
            "-o".to_string(),
            rmeta_path.display().to_string(),
            "-Zunstable-options".to_string(),
            format!(
                "-Cunsafe-allow-abi-mismatch={}",
                run_compiler::target_modifier_flag_names().join(",")
            ),
            rs_input_path.display().to_string(),
        ];
        if let Some(sysroot) = sysroot_path() {
            rustc_args.push(format!("--sysroot={}", sysroot.display()));
        }
        if let Some(target) = &target {
            rustc_args.push(format!("--target={}", target));
        }
        rustc_args.extend(extern_args.iter().cloned());
        rustc_args.extend(self.extra_rustc_args.iter().cloned());
        run_rustc(&rustc_args)?;

        args.push("--source-crate-name=test_crate".to_string());
        args.extend(extern_args);
        args.push(format!("--extern=test_crate={}", rmeta_path.display()));
        if let Some(sysroot) = sysroot_path() {
            args.push(format!("--sysroot={}", sysroot.display()));
        }
        if let Some(target) = &target {
            args.push(format!("--target={}", target));
        }

        let cmdline = Cmdline::new(&args)?;
        run_with_cmdline_args(&cmdline)?;

        Ok(TestResult { h_path, rs_path, error_report_out_path })
    }
}

// TODO(lukasza): b/261074843 - Go back to exact string matching (and hardcoding thunk
// names) once we are using stable name mangling.
// ("Go back" = more or less revert cl/492292910 + manual review and
// tweaks.)
fn assert_body_matches(actual: &str, expected: &str) {
    fn build_regex(expected_body: &str) -> Regex {
        let patt = regex::escape(expected_body);
        let patt = format!("^{patt}"); // Not always matching $ enables prefix checks below.
        let patt = patt.replace("ANY_IDENTIFIER_CHARACTERS", "[a-zA-Z0-9_]*");
        RegexBuilder::new(&patt).multi_line(false).dot_matches_new_line(false).build().unwrap()
    }
    let is_whole_h_body_matching = {
        match build_regex(expected).shortest_match(&actual) {
            None => false,
            Some(len) => len == actual.len(),
        }
    };
    if !is_whole_h_body_matching {
        let longest_matching_expectation_len = (0..=expected.len())
            .rev() // Iterating from longest to shortest prefix
            .filter(|&len| {
                expected
                    .get(0..len) // Only valid UTF-8 boundaries
                    .filter(|prefix| build_regex(prefix).is_match(&actual))
                    .is_some()
            })
            .next() // Getting the first regex that matched
            .unwrap(); // We must get a match at least for 0-length expected body
        let longest_matching_regex = build_regex(&expected[0..longest_matching_expectation_len]);
        let len_of_longest_match = longest_matching_regex.shortest_match(&actual).unwrap(); // Again
                                                                                            // - we must
                                                                                            // get a
                                                                                            // match
                                                                                            // at least
                                                                                            // for 0-length
                                                                                            // expected
                                                                                            // body
        let mut marked_body = actual.to_string();
        marked_body.insert_str(len_of_longest_match, "!!!>>>");
        let mut marked_pattern = expected.to_string();
        marked_pattern.insert_str(longest_matching_expectation_len, "!!!>>>");
        panic!(
            "Mismatched expectations:\n\
                #### Actual body (first mismatch follows the \"!!!>>>\" marker):\n\
                {marked_body}\n\
                #### Mismatched pattern (mismatch follows the \"!!!>>>\" marker):\n\
                {marked_pattern}"
        );
    }
}

// TODO: b/455963829 - Replace this with golden test so it's easier to update.
#[gtest]
fn test_error_reporting_generation() -> Result<()> {
    let test_args =
        TestArgs::default_args()?.with_error_report_out("error_report.json").with_rs_input(
            r#"
            pub struct Unsupported<T> {
                pub field: T,
            }
            "#,
        );

    let test_result = test_args.run().expect("Error report generation should succeed");
    let Some(error_report_out_path) = test_result.error_report_out_path.as_ref() else {
        bail!("expected error_report_out_path to be Some");
    };
    expect_that!(error_report_out_path.exists(), eq(true));
    let error_report = std::fs::read_to_string(&error_report_out_path)?;
    let expected_error_report = r#"[
  {
    "source_language": "Rust",
    "name": "test_crate::Unsupported",
    "errors": [
      {
        "fmt": "crubit.rs/errors/unsupported_type: Generic types are not supported yet (b/259749095)"
      }
    ]
  }
]"#;
    expect_that!(error_report, eq(expected_error_report));
    Ok(())
}

#[gtest]
fn test_error_reporting_generation_const_generics() -> Result<()> {
    let test_args = TestArgs::default_args()?
        .with_extra_crubit_args(&["--crate-feature=self=generics"])
        .with_error_report_out("error_report.json")
        .with_rs_input(
            r#"
            pub struct Unsupported<const N: usize> {
                pub field: [u8; N],
            }
            "#,
        );

    let test_result = test_args.run().expect("Error report generation should succeed");
    let Some(error_report_out_path) = test_result.error_report_out_path.as_ref() else {
        bail!("expected error_report_out_path to be Some");
    };
    expect_that!(error_report_out_path.exists(), eq(true));
    let error_report = std::fs::read_to_string(&error_report_out_path)?;
    let expected_error_report = r#"[
  {
    "source_language": "Rust",
    "name": "test_crate::Unsupported",
    "errors": [
      {
        "fmt": "crubit.rs/errors/unsupported_type: `const`-generic ADTs are not supported yet (b/259749095)"
      }
    ]
  }
]"#;
    expect_that!(error_report, eq(expected_error_report));
    Ok(())
}

#[gtest]
fn test_with_include_guard() -> Result<()> {
    let test_args =
        TestArgs::default_args()?.with_include_guard("CRUBIT_GENERATED_HEADER_FOR_test_crate_");
    let test_result = test_args.run().expect("Customized include guard should succeed");

    expect_that!(test_result.h_path.exists(), eq(true));
    let temp_dir_str = test_args.tempdir.path().to_str().unwrap();
    let cc_api = std::fs::read_to_string(&test_result.h_path)?;
    #[rustfmt::skip]
    assert_body_matches(
        &cc_api,
        &format!(
            "{}\n{}\n{}",
r#"// Automatically @generated C++ bindings for the following Rust crate:
// test_crate
// Features: <none>

// clang-format off
#ifndef CRUBIT_GENERATED_HEADER_FOR_test_crate_
#define CRUBIT_GENERATED_HEADER_FOR_test_crate_

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
#pragma clang diagnostic ignored "-Wunused-private-field"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
#pragma clang diagnostic ignored "-Wignored-attributes"
#pragma clang diagnostic ignored "-Wshadow"

#pragma clang assume_nonnull begin

namespace test_crate::public_module {
"#,
format!("// Generated from: {temp_dir_str}/test_crate.rs;l=2"),
r#"void public_function();

namespace __crubit_internal {
extern "C" void
__crubit_thunk_ANY_IDENTIFIER_CHARACTERS();
}
inline void public_function() {
  return __crubit_internal::
      __crubit_thunk_ANY_IDENTIFIER_CHARACTERS();
}

}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
#endif  // CRUBIT_GENERATED_HEADER_FOR_test_crate_
"#
        ),
    );
    Ok(())
}

#[gtest]
fn test_happy_path() -> Result<()> {
    let test_args = TestArgs::default_args()?;
    let test_result = test_args.run().expect("Default args should succeed");

    expect_that!(test_result.h_path.exists(), eq(true));
    let temp_dir_str = test_args.tempdir.path().to_str().unwrap();
    let cc_api = std::fs::read_to_string(&test_result.h_path)?;
    #[rustfmt::skip]
    assert_body_matches(
        &cc_api,
        &format!(
            "{}\n{}\n{}",
r#"// Automatically @generated C++ bindings for the following Rust crate:
// test_crate
// Features: <none>

// clang-format off
#pragma once

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
#pragma clang diagnostic ignored "-Wunused-private-field"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
#pragma clang diagnostic ignored "-Wignored-attributes"
#pragma clang diagnostic ignored "-Wshadow"

#pragma clang assume_nonnull begin

namespace test_crate::public_module {
"#,
format!("// Generated from: {temp_dir_str}/test_crate.rs;l=2"),
r#"void public_function();

namespace __crubit_internal {
extern "C" void
__crubit_thunk_ANY_IDENTIFIER_CHARACTERS();
}
inline void public_function() {
  return __crubit_internal::
      __crubit_thunk_ANY_IDENTIFIER_CHARACTERS();
}

}

#pragma clang assume_nonnull end

#pragma clang diagnostic pop
"#
        ),
    );

    expect_that!(test_result.rs_path.exists(), eq(true));
    let cc_api_impl = std::fs::read_to_string(&test_result.rs_path)?;
    assert_body_matches(
        &cc_api_impl,
        r#"// Automatically @generated C++ bindings for the following Rust crate:
// test_crate
// Features: <none>

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_ANY_IDENTIFIER_CHARACTERS()
-> () {
    unsafe { ::test_crate::public_module::public_function() }
}
"#,
    );
    Ok(())
}

/// `test_cmdline_error_propagation` tests that errors from `Cmdline::new`
/// get propagated. More detailed test coverage of various specific
/// error types can be found in tests in `cmdline.rs`.
#[gtest]
fn test_cmdline_error_propagation() -> Result<()> {
    let err = TestArgs::default_args()?
        .with_extra_crubit_args(&["--unrecognized-crubit-flag"])
        .run()
        .expect_err("--unrecognized_crubit_flag should trigger an error");

    let msg = format!("{err:#}");
    expect_that!(msg, contains_substring("unexpected argument '--unrecognized-crubit-flag'"));
    Ok(())
}

/// `test_run_compiler_error_propagation` tests that errors from
/// `run_compiler` get propagated. More detailed test coverage of
/// various specific error types can be found in tests in `run_compiler.
/// rs`.
#[gtest]
fn test_run_compiler_error_propagation() -> Result<()> {
    let err = TestArgs::default_args()?
        .with_extra_rustc_args(&["--unrecognized-rustc-flag"])
        .run()
        .expect_err("--unrecognized-rustc-flag should trigger an error");

    let msg = format!("{err:#}");
    expect_that!(msg, eq("Errors reported by Rust compiler."));
    Ok(())
}

/// `test_rustc_with_panic_unwind` tests that `panic=unwind`
/// is supported at least nominally.
///
/// This is tested at the `cc_bindings_from_rs.rs` level instead of at the
/// `bindings.rs` level, because `run_compiler_test_support` doesn't
/// support specifying a custom panic mechanism.
#[gtest]
fn test_rustc_with_panic_unwind() -> Result<()> {
    let _ = TestArgs::default_args()?
        .with_panic_mechanism("unwind")
        .run()
        .expect("panic=unwind should not cause an error");
    Ok(())
}

#[gtest]
fn test_rustc_with_panic_abort() -> Result<()> {
    let _ = TestArgs::default_args()?
        .with_panic_mechanism("abort")
        .run()
        .expect("panic=abort should not cause an error");
    Ok(())
}

/// `test_invalid_h_out_path` tests not only the specific problem of an
/// invalid `--h-out` argument, but also tests that errors from
/// `run_with_tcx` are propagated.
#[gtest]
fn test_invalid_h_out_path() -> Result<()> {
    let err = TestArgs::default_args()?
        .with_h_path("../..")
        .run()
        .expect_err("Unwriteable --h-out should trigger an error");

    let msg = format!("{err:#}");
    expect_that!(
        msg,
        contains_substring("Error when writing to ../..: Is a directory (os error 21)")
    );
    Ok(())
}

#[gtest]
fn test_crate_features() -> Result<()> {
    let test_args = TestArgs::default_args()?.with_extra_crubit_args(&[
        "--default-features=supported",
        "--crate-feature=self=ctor_plain_values",
    ]);
    let test_result = test_args.run()?;
    let cc_api = std::fs::read_to_string(&test_result.h_path)?;
    expect_that!(
        cc_api,
        starts_with(
            "// Automatically @generated C++ bindings for the following Rust crate:\n\
            // test_crate\n\
            // Features: ctor_plain_values, impl_cxx_extern_type, supported, types"
        )
    );
    Ok(())
}

#[gtest]
fn test_crate_disabled_features() -> Result<()> {
    let test_args = TestArgs::default_args()?.with_extra_crubit_args(&[
        "--default-features=supported,ctor_plain_values",
        "--crate-disabled-feature=self=ctor_plain_values",
    ]);
    let test_result = test_args.run()?;
    let cc_api = std::fs::read_to_string(&test_result.h_path)?;
    expect_that!(
        cc_api,
        starts_with(
            "// Automatically @generated C++ bindings for the following Rust crate:\n\
            // test_crate\n\
            // Features: impl_cxx_extern_type, supported, types"
        )
    );
    Ok(())
}

#[gtest]
fn test_crate_default_features() -> Result<()> {
    let test_args =
        TestArgs::default_args()?.with_extra_crubit_args(&["--default-features=supported"]);
    let test_result = test_args.run()?;
    let cc_api = std::fs::read_to_string(&test_result.h_path)?;
    expect_that!(
        cc_api,
        starts_with(
            "// Automatically @generated C++ bindings for the following Rust crate:\n\
            // test_crate\n\
            // Features: impl_cxx_extern_type, supported, types"
        )
    );
    Ok(())
}

#[gtest]
fn test_crate_rename_reserved_keyword() -> Result<()> {
    let test_args =
        TestArgs::default_args()?.with_extra_crubit_args(&["--crate-rename=some_proto_crate=type"]);
    let test_result = test_args.run()?;
    let rs_body = std::fs::read_to_string(&test_result.rs_path)?;
    expect_that!(rs_body, contains_substring("extern crate some_proto_crate as r#type;"));
    Ok(())
}

#[gtest]
fn test_rustc_with_unstable_target_modifier_flags() -> Result<()> {
    let test_args = TestArgs::default_args()?
        .with_target("aarch64-unknown-linux-gnu")
        .with_extra_rustc_args(&["-Zbranch-protection=bti", "-Zfixed-x18"]);
    let test_result =
        test_args.run().expect("Unstable target modifier flags with '-' should not cause an error");
    let cc_api = std::fs::read_to_string(&test_result.h_path)?;
    expect_that!(cc_api, contains_substring("public_function"));
    Ok(())
}

#[gtest]
fn test_rustfmt_config_path() -> Result<()> {
    let rs_input = "pub fn f(a: f32, b: f32) -> f32 { a + b }\n";

    // Default `rustfmt` config (`max_width = 100`, 4-space indentation): the long mangled thunk
    // signature wraps onto 4-space-indented lines.
    let default_args = TestArgs::default_args()?.with_rs_input(rs_input);
    let default_result = default_args.run()?;
    let default_rs_api_impl = std::fs::read_to_string(&default_result.rs_path)?;
    expect_that!(
        default_rs_api_impl,
        contains_substring(
            "(\n    a: f32,\n    b: f32,\n) -> f32 {\n    unsafe { ::test_crate::f(a, b) }\n}"
        )
    );
    expect_that!(default_rs_api_impl, not(contains_substring("(a: f32, b: f32) -> f32")));
    expect_that!(default_rs_api_impl, not(contains_substring("\t")));

    // Custom `rustfmt.toml` via `--rustfmt-config-path` (`max_width = 200`, `hard_tabs = true`):
    // the thunk signature stays on a single line and the body is tab-indented.
    let custom_dir = tempdir()?;
    let rustfmt_config_path = custom_dir.path().join("rustfmt.toml");
    std::fs::write(
        &rustfmt_config_path,
        "edition = \"2021\"\nmax_width = 200\nhard_tabs = true\n",
    )?;
    let custom_args =
        TestArgs::default_args()?.with_rs_input(rs_input).with_extra_crubit_args(&[&format!(
            "--rustfmt-config-path={}",
            rustfmt_config_path.display()
        )]);
    let custom_result = custom_args.run()?;
    let custom_rs_api_impl = std::fs::read_to_string(&custom_result.rs_path)?;
    expect_that!(
        custom_rs_api_impl,
        contains_substring("(a: f32, b: f32) -> f32 {\n\tunsafe { ::test_crate::f(a, b) }\n}")
    );
    expect_that!(custom_rs_api_impl, not(contains_substring("\n    ")));
    Ok(())
}

/// Compiles `rs_input` to an rmeta named `lib<out_filename>.rmeta` in `tempdir`, using the
/// given `--crate-name` (which may be shared between several rmetas).
fn build_rmeta(
    tempdir: &std::path::Path,
    target: Option<&str>,
    crate_name: &str,
    rs_input: &str,
    out_filename: &str,
    extra_rustc_args: &[String],
) -> Result<PathBuf> {
    let rs_path = tempdir.join(format!("{out_filename}.rs"));
    std::fs::write(&rs_path, rs_input)?;
    let rmeta_path = tempdir.join(format!("lib{out_filename}.rmeta"));
    let mut rustc_args = vec![
        "rustc".to_string(),
        "--codegen=panic=abort".to_string(),
        format!("--crate-name={crate_name}"),
        format!("-Cmetadata={out_filename}"),
        "--crate-type=lib".to_string(),
        "--emit=metadata".to_string(),
        "-o".to_string(),
        rmeta_path.display().to_string(),
        "-Zunstable-options".to_string(),
        format!(
            "-Cunsafe-allow-abi-mismatch={}",
            run_compiler::target_modifier_flag_names().join(",")
        ),
        rs_path.display().to_string(),
    ];
    rustc_args.extend_from_slice(extra_rustc_args);
    if let Some(sysroot) = sysroot_path() {
        rustc_args.push(format!("--sysroot={}", sysroot.display()));
    }
    if let Some(target) = target {
        rustc_args.push(format!("--target={target}"));
    }
    run_rustc(&rustc_args)?;
    Ok(rmeta_path)
}

/// Runs `cc_bindings_from_rs` in rmeta mode with `extra_args` and returns the contents of the
/// generated `(.h, .rs)` files.
fn run_with_rmetas_for_testing(
    tempdir: &std::path::Path,
    target: Option<&str>,
    extra_args: &[String],
) -> Result<(String, String)> {
    let h_out = tempdir.join("out.h");
    let rs_out = tempdir.join("out.rs");
    let mut args = vec![
        "cc_bindings_from_rs".to_string(),
        format!("--h-out={}", h_out.display()),
        format!("--rs-out={}", rs_out.display()),
        "--crubit-support-path-format=<crubit/support/{header}>".to_string(),
        format!("--clang-format-exe-path={CLANG_FORMAT_EXE_PATH}"),
        format!("--rustfmt-exe-path={RUSTFMT_EXE_PATH}"),
        "--enable-rmeta-interface".to_string(),
        format!("-Ldependency={}", tempdir.display()),
    ];
    args.extend_from_slice(extra_args);
    if let Some(sysroot) = sysroot_path() {
        args.push(format!("--sysroot={}", sysroot.display()));
    }
    if let Some(target) = target {
        args.push(format!("--target={target}"));
    }
    run_with_cmdline_args(&Cmdline::new(&args)?)?;
    Ok((std::fs::read_to_string(&h_out)?, std::fs::read_to_string(&rs_out)?))
}

/// Three crates all named `dep` (two leaves and a parent depending on both), imported under
/// distinct label-encoded `--extern` names.
#[gtest]
fn test_rmeta_dependency_label_encoding() -> Result<()> {
    let tempdir = tempdir()?;
    let target = setup_rustc_target_for_testing(tempdir.path());
    let target = target.as_deref();

    let dep1_rmeta =
        build_rmeta(tempdir.path(), target, "dep", "pub struct Dep1Struct(pub i32);", "dep1", &[])?;
    let dep2_rmeta =
        build_rmeta(tempdir.path(), target, "dep", "pub struct Dep2Struct(pub i32);", "dep2", &[])?;
    let parent_rmeta = build_rmeta(
        tempdir.path(),
        target,
        "dep",
        "extern crate dep1; extern crate dep2; \
         pub struct ParentStruct(pub i32); \
         pub fn pass_dep1(x: dep1::Dep1Struct) -> dep1::Dep1Struct { x } \
         pub fn pass_dep2(x: dep2::Dep2Struct) -> dep2::Dep2Struct { x }",
        "parent",
        &[
            format!("--extern=dep1={}", dep1_rmeta.display()),
            format!("--extern=dep2={}", dep2_rmeta.display()),
        ],
    )?;

    let (h_content, rs_content) = run_with_rmetas_for_testing(
        tempdir.path(),
        target,
        &[
            "--default-features=supported".to_string(),
            "--source-crate-name=_y__y_parent_z_dep".to_string(),
            "--crate-namespace=self=parent_ns".to_string(),
            "--crate-header=_y__y_pkg1_z_dep=dep1.h".to_string(),
            "--crate-namespace=_y__y_pkg1_z_dep=dep1_ns".to_string(),
            "--crate-header=_y__y_pkg2_z_dep=dep2.h".to_string(),
            "--crate-namespace=_y__y_pkg2_z_dep=dep2_ns".to_string(),
            format!("--extern=_y__y_parent_z_dep={}", parent_rmeta.display()),
            format!("--extern=_y__y_pkg1_z_dep={}", dep1_rmeta.display()),
            format!("--extern=_y__y_pkg2_z_dep={}", dep2_rmeta.display()),
        ],
    )?;

    expect_that!(h_content, contains_substring("namespace parent_ns"));
    expect_that!(h_content, contains_substring("::dep1_ns::Dep1Struct"));
    expect_that!(h_content, contains_substring("::dep2_ns::Dep2Struct"));
    expect_that!(rs_content, contains_substring("::_y__y_parent_z_dep::ParentStruct"));
    expect_that!(rs_content, contains_substring("::_y__y_pkg1_z_dep::Dep1Struct"));
    expect_that!(rs_content, contains_substring("::_y__y_pkg2_z_dep::Dep2Struct"));
    Ok(())
}

/// `#![no_std]` detection must still work when the source crate is imported under a
/// label-encoded name that differs from its `--crate-name`.
#[gtest]
fn test_rmeta_no_std_preservation() -> Result<()> {
    let tempdir = tempdir()?;
    let target = setup_rustc_target_for_testing(tempdir.path());
    let target = target.as_deref();

    let nostd_rmeta =
        build_rmeta(tempdir.path(), target, "foo", "#![no_std] pub struct Foo;", "foo", &[])?;

    let (_h_content, rs_content) = run_with_rmetas_for_testing(
        tempdir.path(),
        target,
        &[
            "--source-crate-name=_y__y_nostd_z_foo".to_string(),
            format!("--extern=_y__y_nostd_z_foo={}", nostd_rmeta.display()),
        ],
    )?;

    expect_that!(rs_content, contains_substring("#![no_std]"));
    Ok(())
}
