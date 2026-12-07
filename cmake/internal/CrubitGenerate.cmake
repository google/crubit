# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

include_guard(GLOBAL)

# Returns the Cargo dependency lines every bindings crate needs: the Crubit
# runtime crates the generated code refers to (see `deps_for_bindings` in
# rs_bindings_from_cc/BUILD).
function(_crubit_runtime_cargo_deps out_var)
  _crubit_source_dir(crubit_dir)
  set(support "${crubit_dir}/support")
  set(deps "")
  # Crates whose Bazel targets share a directory get their Cargo manifests
  # under cargo/support, at the path of the crate's sources in support.
  foreach(crate IN ITEMS ctor operator forward_declare oops cref
                         rs_std/dyn_callable_rs rs_std/lossy_formatter
                         extract_cpp_from_rust/inline_cpp_macro)
    cmake_path(GET crate FILENAME name)
    string(APPEND deps
      "${name} = { path = \"${crubit_dir}/cargo/support/${crate}\" }\n")
  endforeach()
  foreach(crate IN ITEMS ffi_11 crubit_support crubit_annotate)
    string(APPEND deps "${crate} = { path = \"${support}/${crate}\" }\n")
  endforeach()
  string(APPEND deps
    "bridge_rust = { package = \"crubit_bridge_rust\", path = \"${support}/crubit_bridge_rust\" }\n"
    "static_assertions = \"1\"\n")
  set(${out_var} "${deps}" PARENT_SCOPE)
endfunction()

# _crubit_generate(
#   CRATE <name>                   Rust crate name of the bindings.
#   LABEL <label>                  Synthetic Bazel-style label of the C++ target.
#   CLANG_ARGS <arg>...            Clang args (may contain generator expressions,
#                                  each element one or more lines).
#   PUBLIC_HEADERS <header>...     Absolute paths (may be generator expressions).
#   TARGET_ARGS_JSON <json>...     One `--target_to_arg` entry per target.
#   [EXTRA_RS_SRCS <file[=ns]>...] Extra Rust sources for the crate.
#   [LINK <target>...]             C++ targets the thunks link against.
#   [DEP_CRATES <crate>...]        Other bindings crates this crate uses.
#   [DEPENDS <file>...])           Additional files that trigger regeneration
#                                  when changed.
#
# Generates bindings with rs_bindings_from_cc and creates:
#   - target `crubit_generate_<name>`, which runs the generator;
#   - static library `crubit::<name>`, the C++ thunks;
#   - `${CRUBIT_CRATES_DIR}/<name>/Cargo.toml`, the Rust crate, patched into
#     `${CRUBIT_CARGO_CONFIG}` as `<name> = "0.0.0"`.
function(_crubit_generate)
  cmake_parse_arguments(PARSE_ARGV 0 ARG ""
    "CRATE;LABEL"
    "CLANG_ARGS;PUBLIC_HEADERS;TARGET_ARGS_JSON;EXTRA_RS_SRCS;LINK;DEP_CRATES;DEPENDS")
  set(crate "${ARG_CRATE}")
  set(dir "${CRUBIT_CRATES_DIR}/${crate}")
  set(rs_out "${dir}/${crate}_rust_api.rs")
  set(cc_out "${dir}/${crate}_rust_api_impl.cc")
  set(ns_out "${dir}/${crate}_namespaces.json")
  set(rsp_template "${dir}/${crate}-$<COMPILE_LANGUAGE>.rsp.in")
  set(rsp_in "${dir}/${crate}-CXX.rsp.in")
  set(rsp "${dir}/${crate}-CXX.rsp")
  set(params "${dir}/${crate}.params")
  set(lines
    "--target=${ARG_LABEL}"
    --rs_out "${rs_out}"
    --cc_out "${cc_out}"
    --namespaces_out "${ns_out}"
    --crubit_support_path_format "\"support/{header}\"")
  list(JOIN ARG_EXTRA_RS_SRCS "," extra_rs_srcs)
  if(extra_rs_srcs)
    list(APPEND lines "--extra_rs_srcs=${extra_rs_srcs}")
  endif()
  foreach(json IN LISTS ARG_TARGET_ARGS_JSON)
    list(APPEND lines --target_to_arg "${json}")
  endforeach()
  _crubit_builtin_headers_target_arg(builtin_json)
  list(APPEND lines --target_to_arg "${builtin_json}")
  list(APPEND lines --)
  list(JOIN lines "\n" content)
  string(APPEND content "\n")
  string(PREPEND content
    "--public_headers=$<JOIN:${ARG_PUBLIC_HEADERS},$<COMMA>>\n")
  _crubit_source_dir(crubit_dir)
  string(APPEND content
    "$<JOIN:${ARG_CLANG_ARGS},\n>\n"
    "-resource-dir\n${CRUBIT_CLANG_RESOURCE_DIR}\n"
    "-I${crubit_dir}\n"
    "-include\n$<JOIN:${ARG_PUBLIC_HEADERS},\n-include\n>\n")
  file(GENERATE OUTPUT "${rsp_template}" CONTENT "${content}")
  # rs_bindings_from_cc attributes headers to targets by the path Clang finds
  # them under, so include directories must be normalized like the headers.
  # (`$<PATH:NORMAL_PATH>` could do this when generating, but needs CMake 3.27.)
  set(normalize "${crubit_dir}/cmake/internal/CrubitNormalizeIncludes.cmake")
  add_custom_command(
    OUTPUT "${rsp}"
    COMMAND "${CMAKE_COMMAND}" "-DIN=${rsp_in}" "-DOUT=${rsp}" -P "${normalize}"
    DEPENDS "${rsp_in}" "${normalize}"
    VERBATIM)

  _crubit_rs_bindings_from_cc(tool)
  add_custom_command(
    OUTPUT "${rs_out}" "${cc_out}" "${ns_out}"
    COMMAND "${CMAKE_COMMAND}" "-DIN=${rsp}" "-DOUT=${params}"
      -P "${crubit_dir}/cmake/internal/CrubitQuoteParams.cmake"
    COMMAND "${tool}" --stderrthreshold=2 "@${params}"
    DEPENDS "${tool}" "${rsp}"
      "${crubit_dir}/cmake/internal/CrubitQuoteParams.cmake"
      ${ARG_PUBLIC_HEADERS} ${ARG_DEPENDS}
    COMMENT "Generating Rust bindings for C++: ${crate}"
    VERBATIM)
  add_custom_target(crubit_generate_${crate} DEPENDS "${rs_out}" "${cc_out}")

  add_library(crubit_impl_${crate} STATIC "${cc_out}")
  add_library(crubit::${crate} ALIAS crubit_impl_${crate})
  add_dependencies(crubit_impl_${crate} crubit_generate_${crate})
  target_link_libraries(crubit_impl_${crate} PUBLIC crubit_support ${ARG_LINK})
  target_compile_features(crubit_impl_${crate} PUBLIC cxx_std_20)

  _crubit_runtime_cargo_deps(deps)
  list(TRANSFORM ARG_DEP_CRATES APPEND " = \"0.0.0\"\n" OUTPUT_VARIABLE dep_lines)
  list(JOIN dep_lines "" dep_lines)
  string(APPEND deps "${dep_lines}")
  file(CONFIGURE OUTPUT "${dir}/Cargo.toml" @ONLY CONTENT [[
# Automatically @generated by Crubit. Do not edit.

[package]
name = "@crate@"
version = "0.0.0"
edition = "2024"

[lib]
path = "@rs_out@"

[dependencies]
@deps@
# Crubit's sources use `cfg(feature = ...)` values that Cargo does not know.
[lints.rust]
unexpected_cfgs = "allow"

[workspace]
]])
  # Redirect the `${crate} = "0.0.0"` dependency to this crate (see
  # CRUBIT_CARGO_CONFIG in _crubit_init_toolchain).
  file(APPEND "${CRUBIT_CARGO_CONFIG}" "${crate} = { path = \"${dir}\" }\n")
endfunction()

# Sets `out_var` to the absolute public headers of `tgt`, a target passed to
# crubit_rust_bindings: its HEADERS, or else its `HEADERS` file set.
function(_crubit_public_headers out_var tgt)
  get_target_property(headers ${tgt} CRUBIT_HEADERS)
  if(NOT headers)
    get_target_property(headers ${tgt} HEADER_SET)
    get_target_property(source_dir ${tgt} SOURCE_DIR)
  endif()
  set(result "")
  foreach(header IN LISTS headers)
    cmake_path(ABSOLUTE_PATH header BASE_DIRECTORY "${source_dir}" NORMALIZE)
    list(APPEND result "${header}")
  endforeach()
  if(NOT result)
    get_target_property(crate ${tgt} CRUBIT_CRATE_NAME)
    message(FATAL_ERROR
      "crubit_rust_bindings(${crate}): no HEADERS and ${tgt} has no FILE_SET HEADERS")
  endif()
  set(${out_var} "${result}" PARENT_SCOPE)
endfunction()

# Sets `out_var` to the `--target_to_arg` JSON entry of `tgt`, a target passed
# to crubit_rust_bindings.
function(_crubit_target_args_json out_var tgt)
  get_target_property(crate ${tgt} CRUBIT_CRATE_NAME)
  get_target_property(features ${tgt} CRUBIT_FEATURES)
  _crubit_public_headers(headers ${tgt})
  list(JOIN headers "\",\"" headers)
  list(JOIN features "\",\"" features)
  set(${out_var}
    "{\"t\":\"//crubit_cmake:${crate}\",\"h\":[\"${headers}\"],\"f\":[\"${features}\"],\"c\":\"${crate}\"}"
    PARENT_SCOPE)
endfunction()

# Sets `out_var` to the targets `tgt` transitively links against, resolving
# aliases. Entries that are not targets (flags, generator expressions, plain
# library names) are skipped.
function(_crubit_transitive_deps out_var tgt)
  set(visited "")
  set(stack "${tgt}")
  while(stack)
    list(POP_BACK stack current)
    foreach(property IN ITEMS LINK_LIBRARIES INTERFACE_LINK_LIBRARIES)
      get_target_property(libs ${current} ${property})
      foreach(lib IN LISTS libs)
        if(lib MATCHES "^::@" OR NOT TARGET "${lib}")
          continue()
        endif()
        get_target_property(aliased ${lib} ALIASED_TARGET)
        if(aliased)
          set(lib "${aliased}")
        endif()
        if(NOT lib IN_LIST visited AND NOT lib STREQUAL tgt)
          list(APPEND visited "${lib}")
          list(APPEND stack "${lib}")
        endif()
      endforeach()
    endforeach()
  endwhile()
  set(${out_var} "${visited}" PARENT_SCOPE)
endfunction()

# Generates the bindings crate for `tgt`. Deferred to the end of the configure
# step (see crubit_rust_bindings), when the target graph is complete.
function(_crubit_finalize tgt)
  _crubit_ensure_std()
  get_target_property(crate ${tgt} CRUBIT_CRATE_NAME)
  _crubit_public_headers(headers ${tgt})
  _crubit_target_args_json(own_args ${tgt})
  get_property(std_args GLOBAL PROPERTY _CRUBIT_STD_TARGET_ARGS)
  set(target_args "${own_args}" "${std_args}")

  # Dependencies with bindings own their headers. Headers of other
  # dependencies belong to no Crubit target, so declarations using them are
  # skipped.
  set(dep_crates "")
  set(dep_headers "")
  _crubit_transitive_deps(deps ${tgt})
  foreach(dep IN LISTS deps)
    get_target_property(dep_crate ${dep} CRUBIT_CRATE_NAME)
    if(dep_crate)
      _crubit_target_args_json(dep_args ${dep})
      list(APPEND target_args "${dep_args}")
      list(APPEND dep_crates "${dep_crate}")
      _crubit_public_headers(headers_of_dep ${dep})
      list(APPEND dep_headers ${headers_of_dep})
    endif()
  endforeach()

  _crubit_clang_args(clang_args ${tgt})
  _crubit_generate(
    CRATE ${crate}
    LABEL "//crubit_cmake:${crate}"
    CLANG_ARGS ${clang_args}
    PUBLIC_HEADERS ${headers}
    TARGET_ARGS_JSON ${target_args}
    LINK ${tgt} crubit::cc_std
    DEP_CRATES cc_std ${dep_crates}
    DEPENDS ${dep_headers})

  # The crate's Rust dependencies need their bindings, and their thunks.
  foreach(dep_crate IN LISTS dep_crates)
    add_dependencies(crubit_generate_${crate} crubit_generate_${dep_crate})
    target_link_libraries(crubit_impl_${crate} PUBLIC crubit::${dep_crate})
  endforeach()
endfunction()
