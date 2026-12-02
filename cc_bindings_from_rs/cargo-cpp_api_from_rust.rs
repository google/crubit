// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

//! This cargo subcommand generates C++ bindings for a given Cargo project.
//! Expectation is that it is invoked within a cargo project directory via:
//!
//! ```shell
//! $ cargo cpp_api_from_rust \
//!   --<cargo-flag> \
//!   ...
//! ```
//! outputting a static library and header file that contain the generated C++ bindings.
//! These outputs can be consumed by a C++ build system (e.g. CMake) to compile Rust into a C++
//! codebase.
//!
//! The cargo project being built must specify a single library target in the root manifest.
//! Generating bindings for multiple packages, such as in a workspace, is not supported. The
//! subcommand will build your target Rust crate, failing with the compiler error if it fails to
//! build.

#![feature(rustc_private)]

use arc_anyhow::{anyhow, bail, Result};
use cargo_metadata::camino::{Utf8Path, Utf8PathBuf};
use cargo_metadata::{Artifact, Message, Metadata, Package, PackageId, Resolve};
use clap::Parser;
use cmdline::Cmdline;
use itertools::Itertools;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::ffi;
use std::fs;
use std::process::{Command, Stdio};
use toposort::{toposort, Dependency};

#[derive(Debug, Parser)]
#[clap(name = "cargo-cpp_api_from_rust")]
#[clap(about = "Generates C++ bindings for a Cargo project", long_about = None)]
#[command(styles = clap_cargo::style::CLAP_STYLING)]
struct Cli {
    #[command(flatten)]
    manifest: clap_cargo::Manifest,
    #[command(flatten)]
    features: clap_cargo::Features,
    #[arg(long, value_name = "DIRECTORY")]
    target_dir: Option<Utf8PathBuf>,
    #[arg(last = true)]
    build_args: Vec<String>,
    #[arg(long, value_name = "DIRECTORY")]
    out_dir: Option<Utf8PathBuf>,
}

struct ArtifactInfo {
    path: Utf8PathBuf,
    name: String,
    hash: String,
    fresh: bool,
}

fn main() -> Result<()> {
    //! This subcommand executes three subtasks to generate bindings:
    //!
    //! 1. Build the target Rust crate, outputting an rlib file.
    //! 2. Run `cpp_api_from_rust` on the rlib file, outputting C++, rs, and h files.
    //! 3. Build a static lib out of the rs file generated in step 2.
    let mut env_args = std::env::args();
    env_args.next(); // Remove the binary name.
    let cli = Cli::try_parse_from(env_args)?;
    let mut metadata = cli.manifest.metadata();
    cli.features.forward_metadata(&mut metadata);
    let metadata = metadata.exec()?;

    let root = metadata.root_package().ok_or_else(|| anyhow!("Failed to find root package"))?;

    let mut build_args = vec![];
    let target_dir = resolve_target_dir(
        cli.target_dir.as_deref().unwrap_or(metadata.target_directory.as_path()),
    )?;
    if let Some(cli_target_dir) = &cli.target_dir {
        build_args.push(format!("--target-dir={}", cli_target_dir));
    }
    if let Some(manifest_path) = &cli.manifest.manifest_path {
        build_args.push(format!("--manifest-path={}", manifest_path.display()));
    } else {
        build_args.push(format!("--manifest-path={}", root.manifest_path));
    }
    if cli.features.all_features {
        build_args.push("--all-features".to_string());
    }
    if cli.features.no_default_features {
        build_args.push("--no-default-features".to_string());
    }
    if !cli.features.features.is_empty() {
        build_args.push(format!("--features={}", cli.features.features.join(",")));
    }
    build_args.extend(cli.build_args.clone());

    let build_artifacts = build_crate_and_stream_artifacts(&build_args)?;
    let toolchain_paths = get_toolchain_paths(&build_args)?;
    let target = resolve_target(&cli.build_args, &toolchain_paths.target_libdir);

    let ctx = BindingGenerationContext::new(
        build_artifacts,
        root.clone(),
        &metadata,
        &target_dir,
        cli.out_dir.as_deref(),
        toolchain_paths,
        target,
    )?;
    let lib_rs_content = ctx.generate_bindings()?;

    ctx.compile_staticlib(lib_rs_content, &metadata)?;

    Ok(())
}

use std::process::Child;

fn stream_cargo_build(
    args: &[String],
) -> Result<(Child, impl Iterator<Item = Result<Artifact, std::io::Error>>)> {
    let mut build_command = Command::new(cargo_bin());
    build_command.args(args);

    let mut command = build_command
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|err| anyhow!("Failed to spawn cargo: {}", err))?;

    let reader = std::io::BufReader::new(
        command.stdout.take().ok_or_else(|| anyhow!("Failed to open cargo stdout"))?,
    );
    // Print out any compiler diagnostics when we walk the iterator leaving only the compiler
    // artifacts.
    Ok((
        command,
        cargo_metadata::Message::parse_stream(reader).filter_map(|message| match message {
            Ok(message) => match message {
                Message::CompilerMessage(msg) => {
                    eprint!("{}", msg);
                    None
                }
                Message::TextLine(msg) => {
                    eprint!("{}", msg);
                    None
                }
                Message::CompilerArtifact(artifact) => Some(Ok(artifact)),
                _ => None,
            },
            Err(err) => Some(Err(err)),
        }),
    ))
}

struct BuildArtifacts {
    pkg_to_artifact: HashMap<String, ArtifactInfo>,
    dep_dirs: Vec<Utf8PathBuf>,
}

fn build_crate_and_stream_artifacts(build_args: &[String]) -> Result<BuildArtifacts> {
    let mut args = vec!["rustc".to_string(), "--message-format=json".to_string()];
    args.extend(build_args.iter().cloned());
    // We rely on filename to extract the metadata hash cargo used for our current build.
    // We attach that hash to the intermediate files we produce to ensure they don't clobber
    // unrelated outputs from different build configurations (the same way cargo does). To do
    // this, our build must emit metadata. The filepath emitted for `.rlib` is the final filepath
    // with no metadata hash included.
    if build_args.iter().any(|s| s == "--") {
        args.push("--emit=metadata,link".to_string());
    } else {
        args.extend(["--".to_string(), "--emit=metadata,link".to_string()]);
    }

    let mut pkg_to_artifact = HashMap::new();
    let mut dep_dirs = BTreeSet::new();
    let (command, stream) = stream_cargo_build(&args)?;
    for artifact in stream {
        let artifact = artifact.map_err(|err| anyhow!("Failed to parse cargo message: {}", err))?;
        for filename in &artifact.filenames {
            if let Some(parent) = filename.parent() {
                dep_dirs.insert(parent.to_owned());
            }
        }
        let find_metadata_file = artifact
            .filenames
            .iter()
            .find(|filename| filename.extension().is_some_and(|ext| ext == "rmeta"));
        let Some(filename) = find_metadata_file else {
            continue;
        };
        let hash =
            filename.file_stem().and_then(|s| s.rsplitn(2, '-').next()).unwrap_or("").to_string();
        pkg_to_artifact.insert(
            artifact.package_id.repr.clone(),
            ArtifactInfo {
                path: filename.clone(),
                name: artifact.target.name.clone(),
                hash,
                fresh: artifact.fresh,
            },
        );
    }

    let cargo_output =
        command.wait_with_output().map_err(|err| anyhow!("Failed to wait for cargo: {}", err))?;
    if !cargo_output.status.success() {
        eprintln!("{}", String::from_utf8_lossy(&cargo_output.stderr));
        bail!("Exiting early due to cargo build failure");
    }

    Ok(BuildArtifacts { pkg_to_artifact, dep_dirs: dep_dirs.into_iter().collect() })
}

struct Directories {
    /// Target-arch specific target directory, e.g.
    /// "/path/to/target/x86_64-unknown-linux-gnu/release".
    profile_dir: Utf8PathBuf,
    /// Profile name, e.g. "release".
    profile_name: String,
    /// Contains target-arch specific dependencies, e.g.
    /// "/path/to/target/x86_64-unknown-linux-gnu/release/deps".
    deps_dir: Utf8PathBuf,
    /// Contains target-arch specific headers, e.g.
    /// "/path/to/target/x86_64-unknown-linux-gnu/release/include".
    headers_dir: Utf8PathBuf,
    /// Contains host-arch specific dependencies (proc macros), e.g.
    /// "/path/to/target/release/deps".
    host_deps_dir: Utf8PathBuf,
}
impl Directories {
    fn new(
        target_dir: Utf8PathBuf,
        profile_dir: Utf8PathBuf,
        out_dir: Option<&Utf8Path>,
    ) -> Result<Self> {
        let profile_name = profile_dir
            .file_name()
            .ok_or_else(|| {
                anyhow!("Expected profile directory '{profile_dir}' to include a profile component")
            })?
            .to_string();
        let profile_dir = target_dir.join(profile_dir);
        let deps_dir = profile_dir.join("deps");
        let headers_dir = out_dir.unwrap_or(profile_dir.as_path()).join("include");
        let host_deps_dir = target_dir.join(&profile_name).join("deps");
        Ok(Directories { profile_dir, profile_name, deps_dir, headers_dir, host_deps_dir })
    }
}

struct CrateBindingInfo<'a> {
    pkg_id_repr: &'a str,
    crate_name: &'a str,
    rs_crate_name: &'a str,
    artifact_path: &'a Utf8Path,
    hash: &'a str,
    fresh: bool,
    is_stdlib: bool,
    stdlib_externs: &'a [(String, Utf8PathBuf)],
}

#[derive(Debug, PartialEq, Eq)]
struct ToolchainPaths {
    target_libdir: Utf8PathBuf,
    sysroot: Utf8PathBuf,
}

struct BindingGenerationContext {
    pkg_to_artifact: HashMap<String, ArtifactInfo>,
    dep_dirs: Vec<Utf8PathBuf>,
    root: Package,
    ordered: Vec<PackageId>,
    dirs: Directories,
    resolve: Resolve,
    toolchain_paths: ToolchainPaths,
    target: Option<String>,
}

fn resolve_target_dir(target_dir: &Utf8Path) -> Result<Utf8PathBuf> {
    if target_dir.is_absolute() {
        return Ok(target_dir.to_owned());
    }
    let cwd = env::current_dir()?;
    let cwd = Utf8PathBuf::try_from(cwd)
        .map_err(|err| anyhow!("Current directory is not valid UTF-8: {}", err))?;
    Ok(cwd.join(target_dir))
}

fn determine_profile_dir_from_path(
    artifact_path: &Utf8Path,
    target_dir: &Utf8Path,
) -> Result<Utf8PathBuf> {
    let rel_path = artifact_path.strip_prefix(target_dir).map_err(|_| {
        anyhow!("Artifact path '{artifact_path}' is not under target dir '{target_dir}'")
    })?;
    let components: Vec<&str> = rel_path.components().map(|c| c.as_str()).collect();
    // Cargo places `.rmeta` artifacts under `<profile>/(deps|build)/...` or
    // `<target>/<profile>/(deps|build)/...`. Matching `deps`/`build` directly handles both
    // hyphenated custom profile names (e.g. `my-custom-profile`) and targets configured via
    // `--target`, custom `.json` specs, `CARGO_BUILD_TARGET`, or `.cargo/config.toml`.
    match components.as_slice() {
        [profile, "deps", _] => Ok(Utf8PathBuf::from(profile)),
        [target, profile, "deps", _] => Ok(Utf8PathBuf::from(target).join(profile)),
        [profile, "build", _, ..] => Ok(Utf8PathBuf::from(profile)),
        [target, profile, "build", _, ..] => Ok(Utf8PathBuf::from(target).join(profile)),
        _ => bail!(
            "Could not determine profile directory from artifact path '{artifact_path}' \
             under target dir '{target_dir}'"
        ),
    }
}

#[derive(PartialOrd, Ord, PartialEq, Eq, Clone, Copy)]
enum LibType {
    Rmeta,
    Rlib,
}

// The order of this enum is load bearing because we rely on the derived ordering.
// It is important that core < alloc < std because they are the dependencies of each other.
#[derive(Debug, PartialOrd, Ord, PartialEq, Eq, Hash, Copy, Clone)]
enum StdlibCrate {
    Core,
    Alloc,
    Std,
    ProcMacro,
}

impl StdlibCrate {
    fn name(&self) -> &str {
        match self {
            StdlibCrate::Core => "core",
            StdlibCrate::Alloc => "alloc",
            StdlibCrate::Std => "std",
            StdlibCrate::ProcMacro => "proc_macro",
        }
    }

    fn from_file_name(name: &str) -> Option<Self> {
        [StdlibCrate::Core, StdlibCrate::Alloc, StdlibCrate::Std, StdlibCrate::ProcMacro]
            .into_iter()
            .find(|lib| name.starts_with(&format!("lib{}-", lib.name())))
    }
}

impl BindingGenerationContext {
    fn new(
        build_artifacts: BuildArtifacts,
        root: Package,
        metadata: &Metadata,
        target_dir: &Utf8Path,
        out_dir: Option<&Utf8Path>,
        toolchain_paths: ToolchainPaths,
        target: Option<String>,
    ) -> Result<Self> {
        let artifact_path = build_artifacts
            .pkg_to_artifact
            .get(&root.id.repr)
            .map(|info| info.path.as_path())
            .ok_or_else(|| anyhow!("Failed to find root package artifact"))?;
        // It's important we check the path of root (and not one of our dependencies) or else we'll
        // get the wrong path.
        let profile_dir = determine_profile_dir_from_path(artifact_path, target_dir)?;
        let dirs = Directories::new(target_dir.to_owned(), profile_dir, out_dir)?;

        let resolve = metadata
            .resolve
            .as_ref()
            .ok_or_else(|| anyhow!("Could not determine crate dependencies"))?;
        let ordered = {
            let nodes = resolve.nodes.iter().map(|n| n.id.clone()).collect::<Vec<_>>();
            let deps = resolve
                .nodes
                .iter()
                .flat_map(|n| {
                    n.dependencies
                        .iter()
                        .map(|dep| Dependency { predecessor: dep.clone(), successor: n.id.clone() })
                })
                .collect::<Vec<_>>();

            let toposort::TopoSortResult { ordered, .. } = toposort(nodes, deps, |a, b| a.cmp(b));
            ordered
        };
        Ok(Self {
            pkg_to_artifact: build_artifacts.pkg_to_artifact,
            dep_dirs: build_artifacts.dep_dirs,
            root,
            ordered,
            dirs,
            resolve: resolve.clone(),
            toolchain_paths,
            target,
        })
    }

    fn find_stdlib_rmetas(lib_dir: &Utf8Path) -> Result<BTreeMap<StdlibCrate, Utf8PathBuf>> {
        let mut paths = Vec::new();
        for entry in std::fs::read_dir(lib_dir)? {
            paths.push(Utf8PathBuf::try_from(entry?.path())?);
        }
        paths.sort();
        struct Archive {
            path: Utf8PathBuf,
            ext: LibType,
            krate: StdlibCrate,
        }

        let crate_chunks = paths
            .into_iter()
            .filter_map(|path| {
                let Some(ext) = path.extension() else {
                    return None;
                };
                let ext = match ext {
                    "rmeta" => LibType::Rmeta,
                    "rlib" => LibType::Rlib,
                    _ => return None,
                };
                let stdlib_crate = path
                    .file_name()
                    .and_then(|file_name| StdlibCrate::from_file_name(file_name))?;
                Some(Archive { path, ext: ext, krate: stdlib_crate })
            })
            .chunk_by(|archive| archive.krate);
        let libs = crate_chunks
            .into_iter()
            .map(|(_, group)| {
                // Select rmeta if available, otherwise rlib.
                group
                    .sorted_by_key(|archive| archive.ext)
                    .next()
                    .expect("chunks_by should not produce empty groups")
            })
            .sorted_by_key(|archive| archive.krate)
            .map(|archive| (archive.krate, archive.path))
            .collect();
        Ok(libs)
    }

    fn stdlib_prelude(stdlib_crates: &BTreeMap<StdlibCrate, Utf8PathBuf>) -> String {
        let mut content = String::from("\n");
        if !stdlib_crates.contains_key(&StdlibCrate::Std) {
            content.push_str("#![no_std]\n");
        }
        for crate_name in [StdlibCrate::Core, StdlibCrate::Alloc, StdlibCrate::ProcMacro] {
            if stdlib_crates.contains_key(&crate_name) {
                content.push_str(&format!("extern crate {};\n", crate_name.name()));
            }
        }
        content.push('\n');
        content
    }

    fn generate_crate_bindings(
        &self,
        info: CrateBindingInfo<'_>,
        pkg_to_header: &mut HashMap<String, String>,
        lib_rs_content: &mut String,
    ) -> Result<()> {
        let deps_dir = &self.dirs.deps_dir;
        let headers_dir = &self.dirs.headers_dir;
        let host_deps_dir = &self.dirs.host_deps_dir;

        let hash_suffix =
            if info.hash.is_empty() { "".to_string() } else { format!("-{}", info.hash) };
        let intermediate_h = deps_dir.join(format!("{}{}.h", info.crate_name, hash_suffix));
        let final_h_filename = format!("crubit/{}.h", info.crate_name);
        let final_h = headers_dir.join(&final_h_filename);
        let intermediate_rs = deps_dir.join(format!("lib{}{}.rs", info.crate_name, hash_suffix));
        lib_rs_content
            .push_str(&format!("#[path = {:?}]\nmod r#{};\n", intermediate_rs, info.rs_crate_name));

        if info.fresh && intermediate_h.exists() && intermediate_rs.exists() {
            pkg_to_header.insert(info.pkg_id_repr.to_string(), final_h_filename);
            if !final_h.exists() {
                fs::copy(&intermediate_h, &final_h)?;
            }
            return Ok(());
        }

        let mut current_args = vec![
            "cpp_api_from_rust".to_string(),
            "--crubit-support-path-format=<support/{header}>".to_string(),
            "--enable-rmeta-interface".to_string(),
            format!("--source-crate-name={}", info.crate_name),
            format!("--h-out={}", intermediate_h),
            format!("--rs-out={}", intermediate_rs),
            format!("--sysroot={}", self.toolchain_paths.sysroot),
            format!("--extern={}={}", info.crate_name, info.artifact_path),
        ];
        if let Some(target) = &self.target {
            current_args.push(format!("--target={}", target));
        }

        if !self.dep_dirs.contains(deps_dir) && deps_dir.exists() {
            current_args.push(format!("-Ldependency={}", deps_dir));
        }
        if !self.dep_dirs.contains(host_deps_dir) && host_deps_dir.exists() {
            current_args.push(format!("-Ldependency={}", host_deps_dir));
        }
        current_args
            .extend(self.dep_dirs.iter().map(|dir| format!("-Ldependency={}", dir.as_str())));

        if info.is_stdlib {
            current_args.push(format!("--crate-namespace=self=rs::{}", info.crate_name));
            current_args
                .push(format!("--crate-namespace={}=rs::{}", info.crate_name, info.crate_name));
        }

        // Pass preceding stdlib dependencies to the current crate
        for (prev_name, prev_path) in info.stdlib_externs {
            current_args.push(format!("--extern={}={}", prev_name, prev_path));
            if let Some(prev_header) = pkg_to_header.get(prev_name.as_str()) {
                current_args.push(format!("--crate-header={}={}", prev_name, prev_header));
                current_args.push(format!("--crate-namespace={}=rs::{}", prev_name, prev_name));
            }
        }

        if !info.is_stdlib {
            let resolve_node = self
                .resolve
                .nodes
                .iter()
                .find(|n| n.id.repr == info.pkg_id_repr)
                .expect("Package must be in resolve graph");
            for dep_pkg_id in &resolve_node.dependencies {
                if let Some(dep_artifact) = self.pkg_to_artifact.get(&dep_pkg_id.repr) {
                    // TODO: Handle overlapping crate names better here.
                    current_args
                        .push(format!("--extern={}={}", dep_artifact.name, dep_artifact.path));
                    if let Some(dep_header) = pkg_to_header.get(&dep_pkg_id.repr) {
                        current_args
                            .push(format!("--crate-header={}={}", dep_artifact.name, dep_header));
                    }
                }
            }
        }

        let cmdline = Cmdline::new(&current_args).map_err(|err| {
            match err.downcast_ref::<clap::Error>() {
                // Explicitly call `clap::Error::exit`, because 1) it results in *colored* output
                // and
                // 2) it uses a zero exit code for specific "errors" (e.g. for `--help` output).
                Some(clap_err) => {
                    let _: std::convert::Infallible = clap_err.exit();
                }

                // Return `err` from `main`.  This will print the error message (no color codes
                // though) and terminate the process with a non-zero exit code.
                None => err,
            }
        })?;
        cpp_api_from_rust_lib::run_with_cmdline_args(&cmdline)?;
        pkg_to_header.insert(info.pkg_id_repr.to_string(), final_h_filename);

        // In cargo-cpp_api_from_rust, each crate's bindings are compiled as submodules
        // of a single combined crate (`[target]_cc_api.rs`). `#![no_std]` is only valid
        // at the crate root, so delete it from submodule files to prevent `unused_attributes`
        // errors.
        if intermediate_rs.exists() {
            let rs_content = fs::read_to_string(&intermediate_rs)?;
            if rs_content.contains("#![no_std]") {
                let updated = rs_content
                    .lines()
                    .filter(|line| line.trim() != "#![no_std]")
                    .collect::<Vec<_>>()
                    .join("\n")
                    + "\n";
                fs::write(&intermediate_rs, updated)?;
            }
        }

        // Final outputs: copy/rename from deps/ to their final locations.
        fs::copy(&intermediate_h, &final_h)?;
        Ok(())
    }

    fn generate_bindings(&self) -> Result<String> {
        let mut pkg_to_header = HashMap::new();
        let headers_dir = &self.dirs.headers_dir;
        let profile_dir = &self.dirs.profile_dir;

        fs::create_dir_all(headers_dir.join("crubit"))?;
        fs::create_dir_all(&self.dirs.deps_dir)?;
        fs::create_dir_all(&self.dirs.host_deps_dir)?;

        // 1. Locate standard library crates and generate bindings for them first.
        let stdlib_crates = Self::find_stdlib_rmetas(&self.toolchain_paths.target_libdir)?;
        let mut lib_rs_content = Self::stdlib_prelude(&stdlib_crates);
        let mut stdlib_externs = Vec::new();
        for (crate_name, rmeta_path) in &stdlib_crates {
            let rs_crate_name = format!("{}_cc_api", crate_name.name().replace('-', "_"));
            self.generate_crate_bindings(
                CrateBindingInfo {
                    pkg_id_repr: crate_name.name(),
                    crate_name: crate_name.name(),
                    rs_crate_name: &rs_crate_name,
                    artifact_path: rmeta_path,
                    hash: "",
                    fresh: true,
                    is_stdlib: true,
                    stdlib_externs: &stdlib_externs,
                },
                &mut pkg_to_header,
                &mut lib_rs_content,
            )?;
            stdlib_externs.push((crate_name.name().to_string(), rmeta_path.to_owned()));
        }

        // 2. Generate bindings for user packages in topological order.
        for pkg_id in self.ordered.iter() {
            let Some(artifact_info) = self.pkg_to_artifact.get(&pkg_id.repr) else {
                continue;
            };
            if !artifact_info.path.starts_with(&profile_dir) {
                // Skip crates outside profile dir, e.g. proc macros.
                continue;
            }
            let crate_name = &artifact_info.name;
            let rs_crate_name = crate_name.replace('-', "_");
            let hash = &artifact_info.hash;

            self.generate_crate_bindings(
                CrateBindingInfo {
                    pkg_id_repr: &pkg_id.repr,
                    crate_name,
                    rs_crate_name: &rs_crate_name,
                    artifact_path: &artifact_info.path,
                    hash,
                    fresh: artifact_info.fresh,
                    is_stdlib: false, // is_stdlib
                    stdlib_externs: &stdlib_externs,
                },
                &mut pkg_to_header,
                &mut lib_rs_content,
            )?;
        }

        Ok(lib_rs_content)
    }

    fn compile_staticlib(&self, lib_rs_content: String, metadata: &Metadata) -> Result<()> {
        let root_name = &self.root.name;
        let deps_dir = &self.dirs.deps_dir;
        let profile_dir = &self.dirs.profile_dir;
        let profile_name = &self.dirs.profile_name;

        let root_artifact = self
            .pkg_to_artifact
            .get(&self.root.id.repr)
            .ok_or_else(|| anyhow!("Failed to find root package artifact"))?;
        let target_name = &root_artifact.name;
        let hash_suffix = if root_artifact.hash.is_empty() {
            "".to_string()
        } else {
            format!("-{}", root_artifact.hash)
        };
        let project_dir = deps_dir.join(format!("{}{}", root_name, hash_suffix));
        fs::create_dir_all(&project_dir)?;

        let lib_rs_path = project_dir.join(format!("{}_cc_api.rs", target_name));
        fs::write(&lib_rs_path, lib_rs_content)?;

        let get_support_dep = |env_var: &str,
                               dep_name: &str,
                               pkg_name: &str,
                               relative_path: &str|
         -> String {
            if let Ok(override_path) = env::var(env_var) {
                format!("{dep_name} = {{ package = {:?}, path = {:?} }}\n", pkg_name, override_path)
            } else if let Some(pkg) = metadata.packages.iter().find(|p| p.name == pkg_name) {
                if pkg.source.as_ref().is_some_and(|source| source.is_crates_io()) {
                    format!(
                        "{dep_name} = {{ package = {:?}, version = \"{}\" }}\n",
                        pkg_name, pkg.version
                    )
                } else {
                    format!(
                        "{dep_name} = {{ package = {:?}, path = {:?} }}\n",
                        pkg_name,
                        pkg.manifest_path
                            .parent()
                            .expect("Manifest path expected to have at least a Cargo.toml segment")
                    )
                }
            } else if let Some(manifest_dir) = option_env!("CARGO_MANIFEST_DIR") {
                let local_path = std::path::Path::new(manifest_dir).join(relative_path);
                if local_path.exists() {
                    format!(
                        "{dep_name} = {{ package = {:?}, path = {:?} }}\n",
                        pkg_name,
                        local_path.canonicalize().unwrap_or(local_path)
                    )
                } else {
                    format!("{dep_name} = {{ package = {:?}, version = \"0.1.0\" }}\n", pkg_name)
                }
            } else {
                format!("{dep_name} = {{ package = {:?}, version = \"0.1.0\" }}\n", pkg_name)
            }
        };

        let crubit_support_dep = get_support_dep(
            "CRUBIT_SUPPORT_RUST_PATH",
            "crubit_support",
            "crubit_support",
            "../../../support/crubit_support",
        );

        let mut cargo_toml_content = format!(
            r#"[package]
name = "{root_name}-cc-api"
version = "0.1.0"
edition = "{edition}"

[workspace]

[lib]
path = "{lib_rs_filename}"
crate-type = ["staticlib"]

[dependencies]
{crubit_support_dep}    "#,
            root_name = root_name,
            edition = self.root.edition,
            lib_rs_filename = lib_rs_path.file_name().unwrap(),
            crubit_support_dep = crubit_support_dep,
        );

        let pkg_id_to_package: HashMap<_, _> =
            metadata.packages.iter().map(|p| (p.id.clone(), p)).collect();
        for pkg in self
            .ordered
            .iter()
            .filter(|pkg_id| {
                self.pkg_to_artifact
                    .get(&pkg_id.repr)
                    // Skip crates outside profile dir, e.g. proc macros.
                    .is_some_and(|art| art.path.starts_with(&profile_dir))
            })
            .filter_map(|pkg_id| pkg_id_to_package.get(pkg_id))
            .filter(|pkg| pkg.name.as_str() != "crubit_support")
        {
            if pkg.source.as_ref().is_some_and(|source| source.is_crates_io()) {
                cargo_toml_content.push_str(&format!("{} = \"{}\"\n", pkg.name, pkg.version));
            } else {
                // If it's not crates.io, we may need a more complex way to resolve it.
                // For now, we'll try to use the path if it's available.
                cargo_toml_content.push_str(&format!(
                    "{} = {{ path = {:?} }}\n",
                    pkg.name,
                    pkg.manifest_path
                        .parent()
                        .expect("Manifest path expected to have at least a Cargo.toml segment")
                ));
            }
        }

        let cargo_toml_path = project_dir.join("Cargo.toml");
        fs::write(&cargo_toml_path, cargo_toml_content)?;

        let mut cargo_build = vec![
            "build".to_string(),
            "--manifest-path".to_string(),
            cargo_toml_path.to_string(),
            "--message-format=json".to_string(),
        ];

        if profile_name.as_str() == "release" {
            cargo_build.push("--release".to_string());
        }
        let (child, stream) = stream_cargo_build(&cargo_build)?;
        let mut cargo_static_lib_path = None;
        for artifact in stream {
            let artifact =
                artifact.map_err(|err| anyhow!("Failed to parse cargo message: {}", err))?;
            if artifact.target.kind.contains(&cargo_metadata::TargetKind::StaticLib) {
                cargo_static_lib_path = artifact.filenames.first().cloned();
                // It's important to consume the entire iterator, even after we've found the
                // artifact, so we don't miss any diagnostics emitted.
            }
        }

        let output = child
            .wait_with_output()
            .map_err(|err| anyhow!("Failed to build staticlib: {}", err))?;
        if !output.status.success() {
            bail!("Cargo build of bindings failed");
        }
        let cargo_static_lib_path =
            cargo_static_lib_path.ok_or_else(|| anyhow!("Failed to find staticlib output"))?;

        let is_msvc = cargo_static_lib_path.extension().is_some_and(|ext| ext == "lib");
        let static_lib_name =
            if is_msvc { format!("{target_name}.lib") } else { format!("lib{target_name}.a") };
        let static_lib_path = profile_dir.join(static_lib_name);

        fs::copy(&cargo_static_lib_path, &static_lib_path).map_err(|err| {
            anyhow!(
                "Failed to copy cargo output to final staticlib path: {}\n{}",
                cargo_static_lib_path,
                err
            )
        })?;

        Ok(())
    }
}

fn cargo_bin() -> &'static ffi::OsStr {
    static CARGO_BIN: std::sync::OnceLock<ffi::OsString> = std::sync::OnceLock::new();
    CARGO_BIN.get_or_init(|| env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

fn parse_toolchain_paths(stdout: &str) -> Result<ToolchainPaths> {
    let mut lines = stdout.lines().map(str::trim).filter(|l| !l.is_empty());
    let target_libdir = lines
        .next()
        .ok_or_else(|| anyhow!("Missing target-libdir line from cargo rustc output"))?;
    let sysroot =
        lines.next().ok_or_else(|| anyhow!("Missing sysroot line from cargo rustc output"))?;
    Ok(ToolchainPaths {
        target_libdir: Utf8PathBuf::from(target_libdir),
        sysroot: Utf8PathBuf::from(sysroot),
    })
}

fn target_from_libdir(target_libdir: &Utf8Path) -> Option<String> {
    let mut rev = target_libdir.components().rev();
    if rev.next()?.as_str() != "lib" {
        return None;
    }
    let triple = rev.next()?.as_str();
    if rev.next()?.as_str() != "rustlib" {
        return None;
    }
    Some(triple.to_string())
}

fn extract_target_arg(build_args: &[String]) -> Option<String> {
    // Stop at any inner `--` separator so rustc arguments are not parsed as Cargo flags.
    let mut iter = build_args.iter().take_while(|arg| arg.as_str() != "--");
    while let Some(arg) = iter.next() {
        if let Some(val) = arg.strip_prefix("--target=") {
            return Some(val.to_string());
        } else if arg == "--target"
            && let Some(val) = iter.next()
        {
            return Some(val.clone());
        }
    }
    None
}

fn resolve_target(build_args: &[String], target_libdir: &Utf8Path) -> Option<String> {
    extract_target_arg(build_args)
        .or_else(|| env::var("CARGO_BUILD_TARGET").ok().filter(|s| !s.is_empty()))
        .or_else(|| target_from_libdir(target_libdir))
}

fn get_toolchain_paths(build_args: &[String]) -> Result<ToolchainPaths> {
    let mut cmd = Command::new(cargo_bin());
    cmd.arg("rustc");
    cmd.args(build_args);

    if !build_args.iter().any(|s| s == "--") {
        cmd.arg("--");
    }
    cmd.args(["--print", "target-libdir", "--print", "sysroot"]);

    let output = cmd.output().map_err(|err| anyhow!("Failed to run cargo rustc: {}", err))?;
    if !output.status.success() {
        bail!(
            "Failed to get target-libdir and sysroot from cargo rustc: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let stdout = std::str::from_utf8(&output.stdout)?;
    parse_toolchain_paths(stdout)
}

// These tests are only run in OSS.
#[cfg(test)]
mod tests {
    use super::*;

    #[test] // allow_core_test
    fn test_parse_toolchain_paths() {
        let paths =
            parse_toolchain_paths("/sysroot/lib/rustlib/aarch64-unknown-linux-gnu/lib\n/sysroot\n")
                .unwrap();
        assert_eq!(
            paths,
            ToolchainPaths {
                target_libdir: Utf8PathBuf::from(
                    "/sysroot/lib/rustlib/aarch64-unknown-linux-gnu/lib"
                ),
                sysroot: Utf8PathBuf::from("/sysroot"),
            }
        );

        assert!(parse_toolchain_paths("").is_err());
        assert!(parse_toolchain_paths("/only/target_libdir\n").is_err());
    }

    #[test] // allow_core_test
    fn test_target_from_libdir() {
        assert_eq!(
            target_from_libdir(Utf8Path::new("/sysroot/lib/rustlib/aarch64-unknown-linux-gnu/lib"))
                .as_deref(),
            Some("aarch64-unknown-linux-gnu")
        );
        assert_eq!(target_from_libdir(Utf8Path::new("/unexpected/path")), None);
    }

    #[test] // allow_core_test
    fn test_resolve_target_prefers_explicit_flag() {
        let libdir = Utf8Path::new("/sysroot/lib/rustlib/my-board/lib");
        let explicit = vec!["--target=targets/my-board.json".to_string()];
        assert_eq!(resolve_target(&explicit, libdir).as_deref(), Some("targets/my-board.json"));

        let split = vec!["--target".to_string(), "aarch64-unknown-linux-gnu".to_string()];
        assert_eq!(resolve_target(&split, libdir).as_deref(), Some("aarch64-unknown-linux-gnu"));

        let after_bare_opt =
            vec!["--package".to_string(), "--target=aarch64-unknown-linux-gnu".to_string()];
        assert_eq!(
            extract_target_arg(&after_bare_opt).as_deref(),
            Some("aarch64-unknown-linux-gnu")
        );

        // Falls back to the triple inside `target-libdir` when `--target` is not set (e.g.
        // configured via `.cargo/config.toml`).
        let rustc_only =
            vec!["--".to_string(), "--target".to_string(), "ignored-rustc-arg".to_string()];
        assert_eq!(extract_target_arg(&rustc_only), None);
        assert_eq!(
            target_from_libdir(Utf8Path::new("/sysroot/lib/rustlib/thumbv7em-none-eabihf/lib"))
                .as_deref(),
            Some("thumbv7em-none-eabihf")
        );
    }

    #[test] // allow_core_test
    fn test_cmdline_accepts_sysroot_and_target() {
        let args = vec![
            "cpp_api_from_rust".to_string(),
            "--crubit-support-path-format=<support/{header}>".to_string(),
            "--enable-rmeta-interface".to_string(),
            "--source-crate-name=foo".to_string(),
            "--h-out=foo.h".to_string(),
            "--rs-out=foo.rs".to_string(),
            "--sysroot=/path/to/sysroot".to_string(),
            "--target=aarch64-unknown-linux-gnu".to_string(),
            "--extern=foo=libfoo.rmeta".to_string(),
        ];
        let cmdline = Cmdline::new(&args).unwrap();
        assert_eq!(cmdline.sysroot.as_deref(), Some("/path/to/sysroot"));
        assert_eq!(cmdline.target.as_deref(), Some("aarch64-unknown-linux-gnu"));
    }

    #[test] // allow_core_test
    fn test_determine_profile_dir_standard_layouts() {
        let target_dir = Utf8Path::new("/tmp/target");
        assert_eq!(
            determine_profile_dir_from_path(
                Utf8Path::new("/tmp/target/debug/deps/libfoo-1234.rmeta"),
                target_dir,
            )
            .unwrap(),
            Utf8Path::new("debug")
        );
        assert_eq!(
            determine_profile_dir_from_path(
                Utf8Path::new("/tmp/target/release/build/foo/1234/out/libfoo-1234.rmeta"),
                target_dir,
            )
            .unwrap(),
            Utf8Path::new("release")
        );
    }

    #[test] // allow_core_test
    fn test_determine_profile_dir_hyphenated_custom_profile() {
        let target_dir = Utf8Path::new("/tmp/target");
        assert_eq!(
            determine_profile_dir_from_path(
                Utf8Path::new("/tmp/target/my-custom-profile/deps/libfoo-1234.rmeta"),
                target_dir,
            )
            .unwrap(),
            Utf8Path::new("my-custom-profile")
        );
        assert_eq!(
            determine_profile_dir_from_path(
                Utf8Path::new("/tmp/target/my-custom-profile/build/foo/1234/out/libfoo-1234.rmeta"),
                target_dir,
            )
            .unwrap(),
            Utf8Path::new("my-custom-profile")
        );
    }

    #[test] // allow_core_test
    fn test_determine_profile_dir_with_target() {
        let target_dir = Utf8Path::new("/tmp/target");
        // Target triple with a hyphenated custom profile.
        assert_eq!(
            determine_profile_dir_from_path(
                Utf8Path::new(
                    "/tmp/target/aarch64-unknown-linux-gnu/my-custom-profile/deps/libfoo-1234.rmeta"
                ),
                target_dir,
            )
            .unwrap(),
            Utf8Path::new("aarch64-unknown-linux-gnu/my-custom-profile")
        );
        // Custom target name (e.g. from a `.json` target spec).
        assert_eq!(
            determine_profile_dir_from_path(
                Utf8Path::new("/tmp/target/my-board/release/deps/libfoo-1234.rmeta"),
                target_dir,
            )
            .unwrap(),
            Utf8Path::new("my-board/release")
        );
        // Custom profile named `deps` under an explicit target triple.
        assert_eq!(
            determine_profile_dir_from_path(
                Utf8Path::new("/tmp/target/aarch64-unknown-linux-gnu/deps/deps/libfoo-1234.rmeta"),
                target_dir,
            )
            .unwrap(),
            Utf8Path::new("aarch64-unknown-linux-gnu/deps")
        );
        // Build-dir layout under a target triple.
        assert_eq!(
            determine_profile_dir_from_path(
                Utf8Path::new(
                    "/tmp/target/aarch64-unknown-linux-gnu/my-custom-profile/build/foo/1234/out/libfoo-1234.rmeta"
                ),
                target_dir,
            )
            .unwrap(),
            Utf8Path::new("aarch64-unknown-linux-gnu/my-custom-profile")
        );
    }

    #[test] // allow_core_test
    fn test_determine_profile_dir_errors() {
        let target_dir = Utf8Path::new("/tmp/target");
        assert!(determine_profile_dir_from_path(
            Utf8Path::new("/other/debug/deps/libfoo-1234.rmeta"),
            target_dir,
        )
        .is_err());
        assert!(determine_profile_dir_from_path(
            Utf8Path::new("/tmp/target/aarch64-unknown-linux-gnu"),
            target_dir,
        )
        .is_err());
        assert!(determine_profile_dir_from_path(
            Utf8Path::new("/tmp/target/debug/libfoo-1234.rmeta"),
            target_dir,
        )
        .is_err());
    }

    #[test] // allow_core_test
    fn test_resolve_target_dir() {
        assert_eq!(resolve_target_dir(Utf8Path::new("/abs/target")).unwrap(), "/abs/target");
        let resolved = resolve_target_dir(Utf8Path::new("rel/target")).unwrap();
        assert!(resolved.is_absolute());
        assert!(resolved.as_str().ends_with("rel/target"));
    }

    fn write_placeholder_files(dir: &std::path::Path, names: &[&str]) {
        for name in names {
            fs::write(dir.join(name), b"").unwrap();
        }
    }

    #[test] // allow_core_test
    fn test_find_stdlib_rmetas_prefers_rmeta_and_falls_back_to_rlib() {
        let tmp = tempfile::tempdir().unwrap();
        let lib_dir = Utf8PathBuf::try_from(tmp.path().to_path_buf()).unwrap();
        write_placeholder_files(
            tmp.path(),
            &[
                "libstd-4444.rlib",
                "libcore-1111.rlib",
                "libcore-1111.rmeta",
                "liballoc-2222.rmeta",
                "libproc_macro-3333.rlib",
                "liblibc-5555.rlib",
                "libcore_extra-6666.rmeta",
                "libstd-4444.so",
            ],
        );

        let found = BindingGenerationContext::find_stdlib_rmetas(&lib_dir).unwrap();
        let summary: Vec<(StdlibCrate, &str)> =
            found.iter().map(|(&krate, p)| (krate, p.file_name().unwrap())).collect();
        assert_eq!(
            summary,
            vec![
                (StdlibCrate::Core, "libcore-1111.rmeta"),
                (StdlibCrate::Alloc, "liballoc-2222.rmeta"),
                (StdlibCrate::Std, "libstd-4444.rlib"),
                (StdlibCrate::ProcMacro, "libproc_macro-3333.rlib"),
            ]
        );
    }

    #[test] // allow_core_test
    fn test_find_stdlib_rmetas_omits_absent_crates() {
        let tmp = tempfile::tempdir().unwrap();
        let lib_dir = Utf8PathBuf::try_from(tmp.path().to_path_buf()).unwrap();
        write_placeholder_files(
            tmp.path(),
            &["libcore-1111.rlib", "libcompiler_builtins-9999.rlib"],
        );

        let found = BindingGenerationContext::find_stdlib_rmetas(&lib_dir).unwrap();
        assert_eq!(found, BTreeMap::from([(StdlibCrate::Core, lib_dir.join("libcore-1111.rlib"))]));
    }

    #[test] // allow_core_test
    fn test_stdlib_prelude_matches_present_crates() {
        let full = BTreeMap::from([
            (StdlibCrate::Core, Utf8PathBuf::from("libcore.rlib")),
            (StdlibCrate::Alloc, Utf8PathBuf::from("liballoc.rlib")),
            (StdlibCrate::Std, Utf8PathBuf::from("libstd.rlib")),
            (StdlibCrate::ProcMacro, Utf8PathBuf::from("libproc_macro.rlib")),
        ]);
        assert_eq!(
            BindingGenerationContext::stdlib_prelude(&full),
            "\nextern crate core;\nextern crate alloc;\nextern crate proc_macro;\n\n"
        );

        let core_and_alloc = BTreeMap::from([
            (StdlibCrate::Core, Utf8PathBuf::from("libcore.rlib")),
            (StdlibCrate::Alloc, Utf8PathBuf::from("liballoc.rlib")),
        ]);
        assert_eq!(
            BindingGenerationContext::stdlib_prelude(&core_and_alloc),
            "\n#![no_std]\nextern crate core;\nextern crate alloc;\n\n"
        );

        let core_only = BTreeMap::from([(StdlibCrate::Core, Utf8PathBuf::from("libcore.rlib"))]);
        assert_eq!(
            BindingGenerationContext::stdlib_prelude(&core_only),
            "\n#![no_std]\nextern crate core;\n\n"
        );
    }
}
