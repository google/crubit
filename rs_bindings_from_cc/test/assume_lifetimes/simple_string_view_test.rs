// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::prelude::*;

#[gtest]
fn my_test() {
    let sv: simple_string_view::SV<'_> = simple_string_view::SV::default();
    expect_eq!(format!("{}", sv), "");
    let _sv_id = simple_string_view::sv_ident(sv);

    let sv_raw = simple_string_view::sv_make_raw();
    let _sv_raw_id = simple_string_view::sv_ident(sv_raw);

    let sv_alias = simple_string_view::SVA::default();
    let _sv_alias_id = simple_string_view::sva_lb(sv_alias);

    let sv_pair: simple_string_view::SVPair<'_, '_> = simple_string_view::SVPair::default();
    expect_eq!(sv_pair.count, 0);
}

#[gtest]
fn test_move_and_assign_via_copy_with_lifetimes() {
    fn assert_move_and_assign_via_copy<T>()
    where
        T: for<'r> From<ctor::RvalueReference<'r, T>>
            + for<'r> ctor::CtorNew<ctor::RvalueReference<'r, T>>
            + for<'r> ctor::UnpinAssign<&'r T>
            + for<'r> ctor::UnpinAssign<ctor::RvalueReference<'r, T>>,
    {
    }

    fn check_sv<'a>() {
        assert_move_and_assign_via_copy::<simple_string_view::SV<'a>>();
    }
    fn check_sv_pair<'a, 'b>() {
        assert_move_and_assign_via_copy::<simple_string_view::SVPair<'a, 'b>>();
    }

    check_sv();
    check_sv_pair();

    let mut sv1 = simple_string_view::SV::default();
    let mut sv2 = simple_string_view::SV::from(ctor::mov!(&mut sv1));
    let mut sv3 = simple_string_view::SV::default();
    ctor::UnpinAssign::unpin_assign(&mut sv3, &sv2);
    ctor::UnpinAssign::unpin_assign(&mut sv3, ctor::mov!(&mut sv2));
}
