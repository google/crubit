// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! Discovers C++ standard library and sysroot header paths for `cc_std` by
//! preprocessing the target's standard-header entry file with the active C++
//! compiler (`-E -H` for Clang/GCC or `/E /showIncludes` for `clang-cl`/MSVC),
//! then emits a `--target_to_arg` response file for `rs_bindings_from_cc`.

use clap::Parser;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

#[derive(Parser, Debug, Default)]
#[command(about = "Discovers C++ toolchain headers for Crubit cc_std bindings.")]
struct Config {
    /// Path to the active C++ compiler executable.
    #[arg(long)]
    compiler: String,

    /// Input C++ header or translation unit whose `#include`s are discovered.
    #[arg(long)]
    input_cc: String,

    /// Bazel target label owning the discovered headers (e.g. `//support/cc_std:cc_std`).
    #[arg(long)]
    target: String,

    /// Output path for the `--target_to_arg=...` response file.
    #[arg(long)]
    target_args_out: String,

    /// Crubit feature name to include in `--target_to_arg`.
    #[arg(long = "feature")]
    features: Vec<String>,

    /// Extra internal helper header path owned by the target.
    #[arg(long = "extra-hdr")]
    extra_hdrs: Vec<String>,

    /// Restrict discovered header ownership to libc++ headers (for platforms
    /// such as Windows where POSIX libc headers are not bound and platform
    /// CRT/SDK headers should not be claimed by `cc_std`).
    #[arg(long)]
    libcxx_only: bool,

    /// Multiline file containing C++ compiler flags (one flag per line).
    #[arg(long)]
    compiler_flags_file: Option<PathBuf>,

    /// Additional C++ compiler flags passed after `--`.
    #[arg(last = true)]
    compiler_flags: Vec<String>,
}

fn load_compiler_flags(cfg: &mut Config) -> Result<(), String> {
    let Some(flags_file) = &cfg.compiler_flags_file else {
        return Ok(());
    };
    let content = fs::read_to_string(flags_file).map_err(|e| {
        format!("failed to read compiler flags file `{}`: {e}", flags_file.display())
    })?;
    let mut flags: Vec<String> =
        content.lines().map(|line| line.trim_end_matches('\r').to_string()).collect();
    flags.extend(std::mem::take(&mut cfg.compiler_flags));
    cfg.compiler_flags = flags;
    Ok(())
}

fn is_cl_driver(compiler: &str, flags: &[String]) -> bool {
    let lower_name =
        Path::new(compiler).file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
    if matches!(lower_name.as_str(), "clang-cl" | "clang-cl.exe" | "cl" | "cl.exe") {
        return true;
    }
    flags.iter().any(|f| {
        f == "/TP" || f == "/nologo" || f.starts_with("/std:") || f.starts_with("/showIncludes")
    })
}

/// Lexically normalizes a header path to forward slashes, collapsing `.` and
/// `..` segments without resolving symlinks, and strips `cwd` when the path
/// lies inside the current working directory.
fn normalize_header_path(raw: &str, normalized_cwd: Option<&str>) -> String {
    let slash_path = raw.trim().replace('\\', "/");
    let mut parts: Vec<String> = Vec::new();
    let is_abs = slash_path.starts_with('/');
    let mut drive_prefix: Option<String> = None;

    for comp in Path::new(&slash_path).components() {
        match comp {
            Component::Prefix(p) => {
                drive_prefix = Some(p.as_os_str().to_string_lossy().replace('\\', "/"));
            }
            Component::RootDir => {}
            Component::CurDir => {}
            Component::ParentDir => {
                if let Some(last) = parts.last() {
                    if last != ".." {
                        parts.pop();
                    } else if !is_abs {
                        parts.push("..".to_string());
                    }
                } else if !is_abs {
                    parts.push("..".to_string());
                }
            }
            Component::Normal(seg) => {
                parts.push(seg.to_string_lossy().into_owned());
            }
        }
    }

    let mut normalized = String::new();
    if let Some(prefix) = drive_prefix {
        normalized.push_str(&prefix);
        normalized.push('/');
    } else if is_abs {
        normalized.push('/');
    }
    normalized.push_str(&parts.join("/"));

    if let Some(cwd) = normalized_cwd {
        let cwd_with_slash = if cwd.ends_with('/') { cwd.to_string() } else { format!("{cwd}/") };
        if let Some(rel) = normalized.strip_prefix(&cwd_with_slash) {
            return rel.to_string();
        }
    }
    normalized
}

fn parse_included_headers(output: &str, normalized_cwd: Option<&str>) -> Vec<String> {
    let mut seen: HashSet<String> = HashSet::new();
    output
        .lines()
        .map(|line| line.trim_end_matches('\r'))
        .filter_map(|line| {
            // Clang/GCC `-H` prints `<dots> <path>`; `clang-cl`/MSVC `/showIncludes`
            // prints `Note: including file:<spaces><path>`.
            if line.starts_with('.') {
                line.trim_start_matches('.').strip_prefix(' ').map(str::trim)
            } else if let Some(rest) = line.strip_prefix("Note: including file:") {
                Some(rest.trim())
            } else {
                None
            }
        })
        .filter_map(|path| {
            let normalized = normalize_header_path(path, normalized_cwd);
            if normalized.is_empty() {
                None
            } else {
                Some(normalized)
            }
        })
        .filter(|path| seen.insert(path.clone()))
        .collect()
}

fn is_clang_builtin_header(path: &str) -> bool {
    let with_leading = format!("/{path}");
    with_leading.contains("/lib/clang/") || with_leading.contains("/lib64/clang/")
}

fn is_libcxx_header_path(path: &str) -> bool {
    let with_leading = format!("/{path}");
    with_leading.contains("/c++/v1/")
        || with_leading.contains("/libcxx/include/")
        || with_leading.contains("/third_party/stl/")
}

fn libcxx_config_root(path: &str) -> Option<&str> {
    let prefix = path.strip_suffix("__config")?;
    if !prefix.is_empty() && prefix.ends_with('/') {
        Some(prefix)
    } else {
        None
    }
}

/// Quotes a single token for `llvm::cl::TokenizeGNUCommandLine`.
///
/// Unlike POSIX shell, `TokenizeGNUCommandLine` treats `\` as an escape
/// character inside single quotes, so both `\` and `'` must be escaped.
fn quote_gnu_rsp_token(token: &str) -> String {
    let mut out = String::with_capacity(token.len() + 2);
    out.push('\'');
    for ch in token.chars() {
        match ch {
            '\\' | '\'' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out.push('\'');
    out
}

fn build_target_args_rsp(
    cfg: &Config,
    included: &[String],
    normalized_cwd: Option<&str>,
) -> Result<String, String> {
    let normalized_input = normalize_header_path(&cfg.input_cc, normalized_cwd);

    // Strip the active compiler's own Clang resource headers because
    // `rs_bindings_from_cc` supplies builtin headers matching its embedded Clang.
    let non_builtin: Vec<&str> = included
        .iter()
        .map(String::as_str)
        .filter(|path| *path != normalized_input && !is_clang_builtin_header(path))
        .collect();

    let custom_libcxx_roots: Vec<&str> =
        non_builtin.iter().filter_map(|path| libcxx_config_root(path)).collect();

    let has_libcxx = non_builtin.iter().any(|path| is_libcxx_header_path(path))
        || !custom_libcxx_roots.is_empty();
    if !has_libcxx {
        return Err(format!(
            "Crubit could not find libc++ headers for `{}` using compiler `{}`. \
             Ensure the active C++ toolchain provides libc++ headers.",
            cfg.target, cfg.compiler,
        ));
    }

    let owned_discovered = non_builtin.into_iter().filter(|path| {
        !cfg.libcxx_only
            || is_libcxx_header_path(path)
            || custom_libcxx_roots.iter().any(|root| path.starts_with(root))
    });

    let mut seen_target_headers: HashSet<String> = HashSet::new();
    let target_headers: Vec<String> = std::iter::once(normalized_input)
        .filter(|p| !p.is_empty())
        .chain(owned_discovered.map(str::to_string))
        .chain(cfg.extra_hdrs.iter().map(|p| normalize_header_path(p, normalized_cwd)))
        .filter(|path| seen_target_headers.insert(path.clone()))
        .collect();

    let target_entry = serde_json::json!({
        "t": &cfg.target,
        "h": &target_headers,
        "f": &cfg.features,
    })
    .to_string();
    Ok(format!("{}\n", quote_gnu_rsp_token(&format!("--target_to_arg={target_entry}")),))
}

fn run_preprocessor(cfg: &Config) -> Result<String, String> {
    let cl_mode = is_cl_driver(&cfg.compiler, &cfg.compiler_flags);

    let mut cmd = Command::new(&cfg.compiler);
    cmd.args(&cfg.compiler_flags);
    if cl_mode {
        cmd.args(["/TP", "/E", "/showIncludes", &cfg.input_cc]);
    } else {
        cmd.args(["-Wno-unused-command-line-argument", "-x", "c++", "-E", "-H", &cfg.input_cc]);
    }
    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::null());
    cmd.stderr(Stdio::piped());

    let output = cmd.output().map_err(|e| {
        format!(
            "failed to invoke C++ compiler `{}` to discover toolchain headers: {e}",
            cfg.compiler
        )
    })?;
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    if !output.status.success() {
        return Err(format!(
            "C++ compiler `{}` failed (status {}) while discovering toolchain headers for `{}`:\n{}",
            cfg.compiler, output.status, cfg.target, stderr
        ));
    }
    Ok(stderr)
}

fn run(mut cfg: Config) -> Result<(), String> {
    load_compiler_flags(&mut cfg)?;
    let cwd =
        env::current_dir().ok().map(|p: PathBuf| normalize_header_path(&p.to_string_lossy(), None));
    let preprocessor_stderr = run_preprocessor(&cfg)?;
    let included = parse_included_headers(&preprocessor_stderr, cwd.as_deref());
    let target_args_rsp = build_target_args_rsp(&cfg, &included, cwd.as_deref())?;

    fs::write(&cfg.target_args_out, &target_args_rsp)
        .map_err(|e| format!("failed to write `{}`: {e}", cfg.target_args_out))?;
    Ok(())
}

fn main() -> ExitCode {
    let cfg = Config::parse();
    let Err(err) = run(cfg) else {
        return ExitCode::SUCCESS;
    };
    eprintln!("discover_toolchain_headers error: {err}");
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;

    fn base_config() -> Config {
        Config {
            compiler: "clang".to_string(),
            input_cc: "support/cc_std_impl/cc_std_headers.h".to_string(),
            target: "//support/cc_std:cc_std".to_string(),
            target_args_out: "out.target_args.rsp".to_string(),
            features: vec!["all".to_string()],
            extra_hdrs: vec!["support/cc_std_impl/allocator.h".to_string()],
            libcxx_only: false,
            compiler_flags_file: None,
            compiler_flags: vec![],
        }
    }

    fn parse_target_args_json(rsp: &str) -> serde_json::Value {
        let trimmed = rsp.trim();
        let unquoted = trimmed
            .strip_prefix('\'')
            .and_then(|s| s.strip_suffix('\''))
            .expect("expected single-quoted GNU rsp token");
        let json_str =
            unquoted.strip_prefix("--target_to_arg=").expect("expected --target_to_arg= prefix");
        serde_json::from_str(json_str).expect("valid JSON")
    }

    #[gtest]
    fn parses_cli_args_and_loads_compiler_flags_file() {
        let tmp_dir = env::var_os("TEST_TMPDIR").map(PathBuf::from).unwrap_or_else(env::temp_dir);
        let tmp_path =
            tmp_dir.join(format!("crubit_discover_flags_test_{}.params", std::process::id()));
        fs::write(&tmp_path, "-std=c++20\r\n-isystem\nexternal/llvm/include/c++/v1\n").unwrap();

        let mut cfg = Config::try_parse_from([
            "discover_toolchain_headers",
            "--compiler=clang",
            "--input-cc=support/cc_std_impl/cc_std_headers.h",
            "--target=//support/cc_std:cc_std",
            "--target-args-out=out.target_args.rsp",
            "--libcxx-only",
            "--feature=all",
            "--extra-hdr=support/cc_std_impl/allocator.h",
            &format!("--compiler-flags-file={}", tmp_path.display()),
            "--",
            "-DFOO=1",
        ])
        .unwrap();
        load_compiler_flags(&mut cfg).unwrap();
        let _ = fs::remove_file(&tmp_path);

        expect_eq!(cfg.compiler, "clang");
        expect_true!(cfg.libcxx_only);
        expect_eq!(cfg.features, vec!["all"]);
        expect_eq!(
            cfg.compiler_flags,
            vec!["-std=c++20", "-isystem", "external/llvm/include/c++/v1", "-DFOO=1"]
        );
    }

    #[gtest]
    fn normalizes_paths_and_strips_execroot_cwd() {
        expect_eq!(
            normalize_header_path(
                "./external/llvm/include/c++/v1/../v1/vector",
                Some("/work/execroot"),
            ),
            "external/llvm/include/c++/v1/vector"
        );
        expect_eq!(
            normalize_header_path(
                "/work/execroot/external/llvm/include/c++/v1/vector",
                Some("/work/execroot"),
            ),
            "external/llvm/include/c++/v1/vector"
        );
        expect_eq!(
            normalize_header_path("/usr/include/sys/socket.h", Some("/work/execroot")),
            "/usr/include/sys/socket.h"
        );
        expect_eq!(
            normalize_header_path(r".\external\llvm\include\c++\v1\vector", Some("/work/execroot")),
            "external/llvm/include/c++/v1/vector"
        );
    }

    #[gtest]
    fn parses_clang_h_and_show_includes_output() {
        let stderr = "\
. external/llvm/include/c++/v1/vector
.. external/llvm/include/c++/v1/__config
... external/llvm/lib/clang/23/include/stddef.h
. /usr/include/sys/socket.h
. external/llvm/include/c++/v1/vector
Note: including file: C:\\sdk\\include\\c++\\v1\\string
";
        let headers = parse_included_headers(stderr, Some("/work/execroot"));
        expect_eq!(
            headers,
            vec![
                "external/llvm/include/c++/v1/vector",
                "external/llvm/include/c++/v1/__config",
                "external/llvm/lib/clang/23/include/stddef.h",
                "/usr/include/sys/socket.h",
                "C:/sdk/include/c++/v1/string",
            ]
        );
    }

    #[gtest]
    fn builds_target_args_rsp_stripping_compiler_builtins() {
        let cfg = base_config();
        let included: Vec<String> = [
            "support/cc_std_impl/cc_std_headers.h",
            "external/llvm/include/c++/v1/vector",
            "external/llvm/include/c++/v1/__config",
            "external/llvm/lib/clang/23/include/stddef.h",
            "/usr/include/sys/socket.h",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        let rsp = build_target_args_rsp(&cfg, &included, None).unwrap();
        let parsed = parse_target_args_json(&rsp);
        expect_eq!(parsed["t"], "//support/cc_std:cc_std");
        expect_eq!(parsed["f"], serde_json::json!(["all"]));
        expect_eq!(
            parsed["h"],
            serde_json::json!([
                "support/cc_std_impl/cc_std_headers.h",
                "external/llvm/include/c++/v1/vector",
                "external/llvm/include/c++/v1/__config",
                "/usr/include/sys/socket.h",
                "support/cc_std_impl/allocator.h",
            ])
        );
    }

    #[gtest]
    fn libcxx_only_excludes_non_libcxx_sysroot_headers() {
        let mut cfg = base_config();
        cfg.libcxx_only = true;
        let included: Vec<String> = [
            "third_party/stl/cxx17/vector",
            "third_party/crosstool/v18/stable/src/libcxx/include/vector",
            "custom/my_libcxx/__config",
            "custom/my_libcxx/string",
            "third_party/msvc/ucrt/setjmp.h",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        let rsp = build_target_args_rsp(&cfg, &included, None).unwrap();
        let parsed = parse_target_args_json(&rsp);
        expect_eq!(
            parsed["h"],
            serde_json::json!([
                "support/cc_std_impl/cc_std_headers.h",
                "third_party/stl/cxx17/vector",
                "third_party/crosstool/v18/stable/src/libcxx/include/vector",
                "custom/my_libcxx/__config",
                "custom/my_libcxx/string",
                "support/cc_std_impl/allocator.h",
            ])
        );
    }

    #[gtest]
    fn fails_when_libcxx_headers_are_missing() {
        let cfg = base_config();
        let included = vec!["/usr/include/sys/socket.h".to_string()];
        let err = build_target_args_rsp(&cfg, &included, None).unwrap_err();
        expect_that!(err, contains_substring("could not find libc++ headers"));
    }

    #[gtest]
    fn quotes_gnu_rsp_tokens_escaping_quotes_and_backslashes() {
        expect_eq!(
            quote_gnu_rsp_token(r#"--target_to_arg={"h":["a b/c'd\"e\\f"]}"#),
            r#"'--target_to_arg={"h":["a b/c\'d\\"e\\\\f"]}'"#
        );
    }
}
