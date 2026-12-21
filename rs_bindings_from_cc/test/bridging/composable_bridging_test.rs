// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use composable_bridging_lib::{IntFloatPair, Stuff, Vec3};
use googletest::prelude::*;

#[gtest]
fn test_vec3() {
    expect_eq!(composable_bridging_lib::MakeVec3(1.0, 2.0, 3.0), Vec3 { x: 1.0, y: 2.0, z: 3.0 });
}

#[gtest]
fn test_pair() {
    expect_eq!(composable_bridging_lib::MakePair(1, 2.0, true), ((1, 2.0), true));
}

#[gtest]
fn test_optional() {
    expect_eq!(
        composable_bridging_lib::MakeOptionalVec3(1.0, 2.0, 3.0, true),
        Some(Vec3 { x: 1.0, y: 2.0, z: 3.0 })
    );
    expect_eq!(composable_bridging_lib::MakeOptionalVec3(1.0, 2.0, 3.0, false), None);
}

#[gtest]
fn test_map_multiply() {
    expect_eq!(
        composable_bridging_lib::MapMultiply(Some(Vec3 { x: 1.0, y: 2.0, z: 3.0 }), 2.0),
        Some(Vec3 { x: 2.0, y: 4.0, z: 6.0 })
    );
    expect_eq!(composable_bridging_lib::MapMultiply(None, 2.0), None);
}

#[gtest]
fn test_aliases_to_bridge_types() {
    // The C++ aliases are bound as Rust aliases to the bridged types.
    let pair: IntFloatPair = composable_bridging_lib::MakeIntFloatPair(1, 2.0);
    expect_eq!(pair, (1, 2.0));
}

#[gtest]
fn test_vec3_of_structs() {
    expect_eq!(
        composable_bridging_lib::MakeVec3OfStructs(
            Stuff { i: 1, f: 2.0 },
            Stuff { i: 3, f: 4.0 },
            Stuff { i: 5, f: 6.0 }
        ),
        Vec3 { x: Stuff { i: 1, f: 2.0 }, y: Stuff { i: 3, f: 4.0 }, z: Stuff { i: 5, f: 6.0 } }
    );
}

#[gtest]
fn test_greeting() {
    expect_eq!(
        composable_bridging_lib::ReturnProperGreeting(),
        cc_std::std::string_wrapper::from("Hello, world!")
    );
    expect_true!(composable_bridging_lib::IsProperGreeting(cc_std::std::string_wrapper::from(
        "Hello, world!"
    )));
    expect_false!(composable_bridging_lib::IsProperGreeting(cc_std::std::string_wrapper::from(
        "Hi, world!"
    )));
}

#[gtest]
fn test_properly_greet_stuff() {
    expect_eq!(
        composable_bridging_lib::ProperlyGreetStuff(Stuff { i: 1, f: 2.0 }),
        (cc_std::std::string_wrapper::from("Hello, world!"), Stuff { i: 1, f: 2.0 })
    );
}

#[gtest]
fn test_string_view_by_value() {
    fn live(value: cc_std::std::string_view<'static>) -> &'static [u8] {
        &*value.as_bytes()
    }
    expect_eq!(live(composable_bridging_lib::StringViewByValue("Hello".into())), b"Hello");
}

#[gtest]
fn test_return_slice_ref_string_view() -> googletest::Result<()> {
    let value: &[cc_std::std::raw_string_view] =
        &[cc_std::std::raw_string_view::from("return slice ref string view test")];

    // TODO(b/440573418): Eventually this should take an `Alias<[cc_std::std::raw_string_view]>`,
    let result: *const [cc_std::std::raw_string_view] =
        unsafe { composable_bridging_lib::ReturnSliceRefStringView(value as *const [_]) };

    let result: &[cc_std::std::raw_string_view] = unsafe { &*result };

    verify_that!(result.len(), eq(1))?;

    let value: &[u8] = unsafe { &*value[0].as_raw_bytes() };
    let result: &[u8] = unsafe { &*result[0].as_raw_bytes() };
    expect_that!(result, eq(value));
    Ok(())
}

#[gtest]
fn test_status_of_pointer_is_bridged() {
    let result =
        composable_bridging_lib::AcceptsVoidPtrAndReturnsStatusErrorIfNull(core::ptr::null_mut());
    expect_that!(result, status_is(eq(status::absl::StatusCodeError::INVALID_ARGUMENT)));

    let mut thing = true;
    let void_ptr: *mut core::ffi::c_void = &raw mut thing as *mut _;
    let result = composable_bridging_lib::AcceptsVoidPtrAndReturnsStatusErrorIfNull(void_ptr);
    expect_that!(result, ok(eq(&void_ptr)),);
}

#[gtest]
fn test_status_of_slice_ref_is_bridged_as_slice_ptr() {
    let empty_slice: &[core::ffi::c_int] = &[];
    let result =
        composable_bridging_lib::AcceptsSliceAndReturnsStatusErrorIfEmpty(empty_slice as *const _);
    expect_that!(result, status_is(eq(status::absl::StatusCodeError::INVALID_ARGUMENT)));

    let non_empty_slice: &[core::ffi::c_int] = &[1, 2, 3];
    let result = composable_bridging_lib::AcceptsSliceAndReturnsStatusErrorIfEmpty(
        non_empty_slice as *const _,
    );
    expect_that!(result, ok(eq(&(non_empty_slice as *const _))));
}

#[gtest]
fn test_composable_bridge_with_virtual_destructor() {
    let statusor = composable_bridging_lib::MakeStatusOrWithVirtualDestructor();
    expect_true!(statusor.is_ok());

    let _vector = composable_bridging_lib::MakeVectorWithVirtualDestructor();
    let _span = composable_bridging_lib::MakeSpanWithVirtualDestructor();

    let optional = composable_bridging_lib::MakeOptionalWithVirtualDestructor();
    expect_true!(optional.is_some());
}
