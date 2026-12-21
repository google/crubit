// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use proc_macro2::{Span, TokenStream};
use quote::quote;
use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::BufReader;

pub fn to_private_struct_path(input: TokenStream) -> Result<TokenStream, syn::Error> {
    let instantiations = read_instantiations_map()?;
    get_instantiation_struct_name(input, instantiations)
}

fn read_instantiations_map() -> Result<HashMap<String, String>, syn::Error> {
    let path = env::var("CRUBIT_INSTANTIATIONS_FILE").map_err(|err| {
        make_syn_error(format!("Couldn't read 'CRUBIT_INSTANTIATIONS_FILE': {}.", err))
    })?;
    let file = File::open(&path).map_err(|err| {
        make_syn_error(format!("Couldn't read C++ instantiations from '{}': {}", path, err))
    })?;
    let reader = BufReader::new(file);
    serde_json::from_reader(reader)
        .map_err(|err| make_syn_error(format!("Couldn't deserialize JSON from {}: {}", path, err)))
}

fn get_instantiation_struct_name(
    input: TokenStream,
    instantiations: HashMap<String, String>,
) -> Result<TokenStream, syn::Error> {
    // In theory `TokenStream` -> `instantiation_name` translation could go through
    // `token_stream_printer::tokens_to_string`.  This route is not used because:
    // - The dependencies it would bring would run into b/216638047
    // - Extra functionality from that route is not needed (e.g. no need for `__COMMENT__`-aware or
    //   `__SPACE__`-aware processing, nor for special handling of `TokenTree::Group`).
    //
    // TODO(lukasza, hlopko): In the future, extra canonicalization might be
    // considered, so that `std::vector<int>`, and `std::vector<(int)>`, and
    // `std::vector<int32_t>` are treated as equivalent.
    //
    // TODO(lukasza, hlopko): More explicitly ensure that the same canonicalization
    // (e.g. TokenStream->String transformation) is used here and in
    // `rs_bindings_from_cc/collect_instantiations.rs`.
    let instantiation_name = input.to_string().replace(' ', "");

    match instantiations.get(&instantiation_name) {
        Some(concrete_struct_name) => {
            let ident = syn::parse_str::<syn::Ident>(concrete_struct_name)?;
            Ok(
                quote! { __cc_template_instantiations_rs_api :: zz_template_instantiations :: #ident },
            )
        }
        None => Err(make_syn_error(format!(
            "Couldn't find '{}' in the instantiations map {:?}",
            instantiation_name, instantiations
        ))),
    }
}

fn make_syn_error<T: Into<String>>(message: T) -> syn::Error {
    syn::Error::new(Span::call_site(), message.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::{expect_eq, gtest};
    use std::path::Path;

    fn get_error_from_read_instantiations_map(no_error_happened_msg: &str) -> String {
        read_instantiations_map().expect_err(no_error_happened_msg).to_string()
    }

    #[gtest]
    fn test_env_var_not_set() {
        let err_message =
            get_error_from_read_instantiations_map("The env var was unexpectedly set.");

        expect_eq!(
            err_message,
            "Couldn't read 'CRUBIT_INSTANTIATIONS_FILE': environment variable not found."
        );
    }

    #[gtest]
    fn test_instantiations_file_not_found() {
        unsafe {
            env::set_var("CRUBIT_INSTANTIATIONS_FILE", "path/does/not/exist");
        }

        let err_message =
            get_error_from_read_instantiations_map("The file was unexpectedly found.");

        expect_eq!(
            err_message,
            "Couldn't read C++ instantiations from 'path/does/not/exist': No such file or directory (os error 2)"
        );
    }

    #[gtest]
    fn test_instantiations_file_deserialization_error() {
        let path = Path::join(Path::new(&env::var("TEST_TMPDIR").unwrap()), "my_file.not_json");
        std::fs::write(&path, "definitely not json").unwrap();
        unsafe {
            env::set_var("CRUBIT_INSTANTIATIONS_FILE", &path);
        }

        let err_message = get_error_from_read_instantiations_map(
            "The file was unexpectedly deserialized successfully.",
        );

        expect_eq!(
            err_message,
            format!(
                "Couldn't deserialize JSON from {}: expected value at line 1 column 1",
                path.to_str().unwrap()
            )
        );
    }

    #[gtest]
    fn test_instantiations_deserialization_success() {
        let path = Path::join(Path::new(&env::var("TEST_TMPDIR").unwrap()), "instantiations.json");
        let key = "std::string<bool>";
        let value = "__CcTemplateInst_std_string_bool";
        std::fs::write(&path, serde_json::to_string(&HashMap::from([(key, value)])).unwrap())
            .unwrap();
        unsafe {
            env::set_var("CRUBIT_INSTANTIATIONS_FILE", &path);
        }

        let deserialized_map =
            read_instantiations_map().expect("Expected successful deserialization.");

        expect_eq!(deserialized_map, HashMap::from([(key.to_string(), value.to_string())]));
    }

    #[gtest]
    fn test_successful_expansion() {
        let expanded = get_instantiation_struct_name(
            quote! { std::vector<bool> },
            HashMap::from([(
                quote! { std::vector<bool> }.to_string().replace(' ', ""),
                "__std_vector__bool__".to_string(),
            )]),
        )
        .unwrap();
        expect_eq!(
            expanded.to_string(),
            quote! {__cc_template_instantiations_rs_api::zz_template_instantiations::__std_vector__bool__}.to_string()
        );
    }
}
