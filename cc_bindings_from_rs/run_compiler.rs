// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! The `run_compiler` crate mostly wraps and simplifies a subset of APIs
//! from the `rustc_driver` crate, providing an easy way to `run_compiler`.
#![feature(rustc_private, cfg_accessible)]
#![deny(rustc::internal)]

extern crate rustc_driver;
extern crate rustc_interface;
extern crate rustc_lint_defs;
extern crate rustc_log;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;

use arc_anyhow::{anyhow, bail, Result};
use either::Either;
use rustc_interface::interface::Compiler;
use rustc_middle::ty::TyCtxt; // See also <internal link>/ty.html#import-conventions
use rustc_session::config::Input;
use rustc_session::EarlyDiagCtxt;

rustversion::select! {
    before(2026-11-23) => {
        use rustc_session::config::ErrorOutputType;
    }
    _ => {
        use rustc_session::output::ErrorOutputType;
    }
}

/// Returns the names (in `-C`/`-Z` command-line spelling, e.g. `llvm-target-feature`) of all
/// `rustc` target modifier flags.
///
/// Target modifiers cause a compilation error when loading metadata (including `std`) if the
/// crate or sysroot was compiled with target modifiers that we did not pass. But Crubit doesn't
/// care about setting them because it isn't actually going to do codegen, so the returned list is
/// passed to `-Cunsafe-allow-abi-mismatch` (`Options::cg::unsafe_allow_abi_mismatch`) to ignore
/// such mismatches.
pub fn target_modifier_flag_names() -> Vec<String> {
    use rustc_session::config::{OptionsTargetModifiers, CG_OPTIONS, Z_OPTIONS};
    CG_OPTIONS
        .iter()
        .map(|opt| opt.name())
        .chain(Z_OPTIONS.iter().map(|opt| opt.name()))
        .filter(|name| OptionsTargetModifiers::is_target_modifier(name))
        .map(|name| name.replace('_', "-"))
        .collect()
}

/// Wrapper around `rustc_driver::RunCompiler::run` that exposes a
/// simplified API:
/// - Takes a `callback` that will be invoked from within Rust compiler, after parsing and analysis
///   are done,
/// - Compilation will stop after parsing, analysis, and the `callback` are done,
/// - Returns the combined results from the Rust compiler *and* the `callback`.
/// - Is safe to run from unit tests (which may run in parallel / on multiple threads).
pub fn run_compiler<F, R>(rustc_args: &[String], callback: F) -> Result<R>
where
    F: FnOnce(TyCtxt) -> Result<R> + Send,
    R: Send,
{
    run_compiler_with_optional_input(rustc_args, None, callback)
}

pub fn run_compiler_with_input<F, R>(rustc_args: &[String], input: String, callback: F) -> Result<R>
where
    F: FnOnce(TyCtxt) -> Result<R> + Send,
    R: Send,
{
    run_compiler_with_optional_input(rustc_args, Some(input), callback)
}

fn run_compiler_with_optional_input<F, R>(
    rustc_args: &[String],
    input: Option<String>,
    callback: F,
) -> Result<R>
where
    F: FnOnce(TyCtxt) -> Result<R> + Send,
    R: Send,
{
    use std::sync::LazyLock;
    static ENV_LOGGER_INIT: LazyLock<()> = LazyLock::new(|| {
        let early_error_handler = EarlyDiagCtxt::new(ErrorOutputType::default());
        rustc_driver::init_logger(
            &early_error_handler,
            rustc_log::LoggerConfig::from_env("CRUBIT_LOG"),
        );
    });
    LazyLock::force(&ENV_LOGGER_INIT);

    AfterAnalysisCallback::new(rustc_args, callback, input).run()
}

struct AfterAnalysisCallback<'a, F, R>
where
    F: FnOnce(TyCtxt) -> Result<R> + Send,
    R: Send,
{
    args: &'a [String],
    callback_or_result: Either<F, Result<R>>,
    input: Option<String>,
}

impl<'a, F, R> AfterAnalysisCallback<'a, F, R>
where
    F: FnOnce(TyCtxt) -> Result<R> + Send,
    R: Send,
{
    fn new(args: &'a [String], callback: F, input: Option<String>) -> Self {
        Self { args, callback_or_result: Either::Left(callback), input }
    }

    #[cfg_accessible(rustc_driver::run_compiler)]
    fn run_internal(&mut self) -> () {
        rustc_driver::run_compiler(self.args, self)
    }

    #[cfg_accessible(rustc_driver::RunCompiler)]
    fn run_internal(&mut self) -> () {
        rustc_driver::RunCompiler::new(self.args, self).run()
    }

    #[cfg_accessible(rustc_driver::compiler_entrypoint)]
    fn run_internal(&mut self) -> () {
        rustc_driver::compiler_entrypoint(self.args, self)
    }

    /// Runs Rust compiler, and then invokes the stored callback (with
    /// `TyCtxt` of the parsed+analyzed Rust crate as the callback's
    /// argument), and then finally returns the combined results
    /// from Rust compiler *and* the callback.
    fn run(mut self) -> Result<R> {
        // Rust compiler unwinds with a special sentinel value to abort compilation on
        // fatal errors. We use `catch_fatal_errors` to 1) catch such panics and
        // translate them into a Result, and 2) resume and propagate other panics.
        let catch_fatal_errors_result: std::result::Result<
            (),
            rustc_span::fatal_error::FatalError,
        > = rustc_driver::catch_fatal_errors(|| {
            self.run_internal();
        });

        match catch_fatal_errors_result {
            Ok(()) => {}
            // We can ignore the `Err` payloads because the error types have only one value.
            _ => bail!("Errors reported by Rust compiler."),
        };

        self.callback_or_result.right_or_else(|_left| {
            // When rustc cmdline arguments (i.e. `self.args`) are empty (or contain
            // `--help`) then the `after_analysis` callback won't be invoked.  Handle
            // this case by emitting an explicit error at the Crubit level.
            bail!("The Rust compiler had no crate to compile and analyze")
        })
    }
}

impl<'a, F, R> rustc_driver::Callbacks for AfterAnalysisCallback<'a, F, R>
where
    F: FnOnce(TyCtxt) -> Result<R> + Send,
    R: Send,
{
    /// Configures how `rustc` internals work when invoked via `run_compiler`.
    /// Note that `run_compiler_test_support` uses a separate `Config`.
    #[allow(rustc::internal)]
    fn config(&mut self, config: &mut rustc_interface::interface::Config) {
        // When we're generating bindings for an rmeta, we don't have a meaningful source file to
        // pass to `rustc`. We provide a placeholder input so that `rustc` will load our rmeta and
        // process it.
        if let Some(input) = &self.input {
            config.input = Input::Str {
                name: rustc_span::FileName::Custom("lib.rs".into()),
                input: input.clone(),
            };
        }
        // Silence warnings in the target crate to avoid reporting them twice: once when
        // compiling the crate via `rustc` and once when "compiling" the crate
        // via `cc_bindings_from_rs` (the `config` here affects the latter one).
        config.opts.lint_opts.push(("warnings".to_string(), rustc_lint_defs::Level::Allow));
        // Needed for when using a target.json; avoids:
        // error loading target specification: custom targets are unstable and require
        // `-Zunstable-options`
        //
        // TODO: use `Session::unstable_options` instead of
        // `unstable_opts.unstable_options` and remove the function #[allow(rustc::internal)].
        config.opts.unstable_opts.unstable_options = true;
        // Ignore target modifiers; see `target_modifier_flag_names`.
        config.opts.cg.unsafe_allow_abi_mismatch = target_modifier_flag_names();
    }

    fn after_analysis<'tcx>(
        &mut self,
        _compiler: &Compiler,
        tcx: TyCtxt<'tcx>,
    ) -> rustc_driver::Compilation {
        let callback = {
            let temporary_placeholder = Either::Right(Err(anyhow!("unused")));
            std::mem::replace(&mut self.callback_or_result, temporary_placeholder)
                .left_or_else(|_| panic!("`after_analysis` should only run once"))
        };
        self.callback_or_result = Either::Right(callback(tcx));

        rustc_driver::Compilation::Stop
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::{expect_eq, expect_false, gtest};
    use run_compiler_test_support::setup_rustc_target_for_testing;
    use run_compiler_test_support::sysroot_path;
    use tempfile::tempdir;

    const DEFAULT_RUST_SOURCE_FOR_TESTING: &'static str = r#" pub mod public_module {
                    pub fn public_function() {
                        private_function()
                    }

                    fn private_function() {}
                }
            "#;

    #[gtest]
    fn test_run_compiler_rustc_error_propagation() -> Result<()> {
        let rustc_args = vec![
            "run_compiler_unittest_executable".to_string(),
            "--unrecognized-rustc-flag".to_string(),
        ];
        let err = run_compiler(&rustc_args, |_tcx| Ok(()))
            .expect_err("--unrecognized-rustc-flag should trigger an error");

        let msg = format!("{err:#}");
        expect_eq!("Errors reported by Rust compiler.", msg);
        Ok(())
    }

    /// `test_run_compiler_empty_args` tests that we gracefully handle scenarios
    /// where `rustc` doesn't compile anything (e.g. when there are no
    /// cmdline args).
    #[gtest]
    fn test_run_compiler_no_args_except_argv0() -> Result<()> {
        let rustc_args = vec!["run_compiler_unittest_executable".to_string()];
        let err = run_compiler(&rustc_args, |_tcx| Ok(()))
            .expect_err("Empty `rustc_args` should trigger an error");

        let msg = format!("{err:#}");
        expect_eq!("The Rust compiler had no crate to compile and analyze", msg);
        Ok(())
    }

    /// `test_run_compiler_help` tests that we gracefully handle scenarios where
    /// `rustc` doesn't compile anything (e.g. when passing `--help`).
    #[gtest]
    fn test_run_compiler_help() -> Result<()> {
        let rustc_args = vec!["run_compiler_unittest_executable".to_string(), "--help".to_string()];
        let err = run_compiler(&rustc_args, |_tcx| Ok(()))
            .expect_err("--help passed to rustc should trigger an error");

        let msg = format!("{err:#}");
        expect_eq!("The Rust compiler had no crate to compile and analyze", msg);
        Ok(())
    }

    /// `test_run_compiler_no_output_file` tests that we stop the compilation
    /// midway (i.e. that we return `Stop` from `after_analysis`).
    #[gtest]
    fn test_run_compiler_no_output_file() -> Result<()> {
        let tmpdir = tempdir()?;

        let rs_path = tmpdir.path().join("input_crate.rs");
        std::fs::write(&rs_path, DEFAULT_RUST_SOURCE_FOR_TESTING)?;

        let out_path = tmpdir.path().join("unexpected_output.o");
        let mut rustc_args = vec![
            // Default parameters.
            "run_compiler_unittest_executable".to_string(),
            "--crate-type=lib".to_string(),
            rs_path.display().to_string(),
            // Test-specific parameter: asking for after-analysis output
            "-o".to_string(),
            out_path.display().to_string(),
        ];
        if let Some(sysroot) = sysroot_path() {
            rustc_args.push(format!("--sysroot={}", sysroot.display()));
        }
        if let Some(target_arg) = setup_rustc_target_for_testing(tmpdir.path()) {
            rustc_args.push(format!("--target={}", target_arg));
        }

        run_compiler(&rustc_args, |_tcx| Ok(()))?;

        // Verify that compilation didn't continue after the initial analysis.
        expect_false!(out_path.exists());
        Ok(())
    }
}
