// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Runs a subprocess with a string as its standard input.

use anyhow::{bail, Context, Result};
use std::ffi::OsStr;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

/// Pipes `input` to the standard input of `exe_path` with `args` and returns its captured stdout.
///
/// Writes `input` on a scoped worker thread while reading stdout/stderr on the calling thread so
/// inputs larger than the OS pipe buffer cannot deadlock.
pub fn pipe_string_through_process(
    input: &str,
    exe_name: &str,
    exe_path: &Path,
    args: impl IntoIterator<Item = impl AsRef<OsStr>>,
) -> Result<String> {
    let mut child = Command::new(exe_path)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("Failed to spawn {exe_name} at {exe_path:?}"))?;

    let mut stdin =
        child.stdin.take().with_context(|| format!("Failed to open {exe_name} stdin"))?;
    let (write_res, output_res) = std::thread::scope(|s| {
        let write_handle = s.spawn(move || stdin.write_all(input.as_bytes()));
        let output_res = child.wait_with_output();
        let write_res = match write_handle.join() {
            Ok(res) => res,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        (write_res, output_res)
    });

    let output = output_res.with_context(|| format!("Failed to read {exe_name} output"))?;

    if !output.status.success() {
        bail!(
            "{exe_name} exited with status {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
    }

    write_res.with_context(|| format!("Failed to write to {exe_name} stdin"))?;

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;

    use super::Result;

    /// Returns an input that is larger than the usual OS pipe buffer (64 KiB).
    fn large_input() -> String {
        (0..4000).map(|i| format!("pub fn func_{i}(x: i32) -> i32 {{ x + {i} }}\n")).collect()
    }

    #[gtest]
    fn test_missing_binary() {
        let result = pipe_string_through_process(
            "fn main() {}",
            "nonexistent_formatter",
            Path::new("/nonexistent/formatter/binary"),
            [] as [&str; 0],
        );
        expect_that!(result, err(anything()));
    }

    /// A process that exits early with an error must give its exit status and `stderr`, and not
    /// an `EPIPE` error from the write to `stdin`.
    #[gtest]
    fn test_failed_process() {
        let input = large_input();
        expect_that!(input.len(), gt(128 * 1024));
        let result = pipe_string_through_process(
            &input,
            "rustfmt",
            Path::new(external_binaries::RUSTFMT_EXE_PATH),
            ["--nonexistent-flag-for-test"],
        );
        let err_msg = format!("{:#}", result.unwrap_err());
        expect_that!(err_msg, contains_substring("rustfmt exited with status"));
        expect_that!(err_msg, not(contains_substring("Failed to write to rustfmt stdin")));
    }

    #[gtest]
    fn test_large_input() -> Result<()> {
        let input = large_input();
        expect_that!(input.len(), gt(128 * 1024));
        let formatted = pipe_string_through_process(
            &input,
            "rustfmt",
            Path::new(external_binaries::RUSTFMT_EXE_PATH),
            ["--edition=2021"],
        )?;
        expect_that!(formatted, contains_substring("pub fn func_3999"));
        Ok(())
    }

    /// `cat` writes to `stdout` while it reads `stdin`. This deadlocks if all of `stdin` is
    /// written before `stdout` is read.
    #[cfg(unix)]
    #[gtest]
    fn test_large_output() -> Result<()> {
        let input = large_input();
        expect_that!(input.len(), gt(128 * 1024));
        let echoed =
            pipe_string_through_process(&input, "cat", Path::new("/bin/cat"), [] as [&str; 0])?;
        expect_that!(echoed, eq(&input));
        Ok(())
    }
}
