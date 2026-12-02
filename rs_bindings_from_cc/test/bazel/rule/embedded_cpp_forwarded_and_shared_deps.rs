// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use aliased_features::SomeType;
use inline_cpp_macro::{global_cpp, inline_cpp};
use my_lib::math_dependency::MyStruct;

global_cpp! {
    #include <cstddef>
    #include "rs_bindings_from_cc/test/bazel/rule/features_lib.h"
    #include "rs_bindings_from_cc/test/bazel/rule/math_dependency.h"
    #include "support/rs_std/str_ref.h"
}

pub fn forwarded_str_ref_len(s: &str) -> usize {
    let get_len = inline_cpp! {
        (rs::StrRef s) -> size_t {
          return s.size();
        }
    };
    get_len(s)
}

pub fn shared_and_aliased_cpp_deps_sum(x: i32, y: i32) -> i32 {
    let sum_both = inline_cpp! {
        (math_dependency::MyStruct m, SomeType s) -> int {
          return m.x + s.value;
        }
    };
    sum_both(MyStruct { x }, SomeType { value: y })
}
