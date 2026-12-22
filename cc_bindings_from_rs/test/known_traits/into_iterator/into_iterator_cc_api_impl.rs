// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated C++ bindings for the following Rust crate:
// into_iterator_rust_golden

#![allow(unused_unsafe, deprecated, non_snake_case, unreachable_code)]
#![allow(improper_ctypes_definitions)]
#![deny(warnings)]

extern crate alloc;
extern crate core;
#[allow(unused_imports)]
use ::crubit_support::internal as __crubit;

const _: () = assert!(
    ::core::mem::size_of::<::into_iterator_rust_golden::ContainerWithInherentBegin>() == 12
);
const _: () = assert!(
    ::core::mem::align_of::<::into_iterator_rust_golden::ContainerWithInherentBegin>() == 4
);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_begin(
    __self: &'static ::into_iterator_rust_golden::ContainerWithInherentBegin,
) -> i32 {
    unsafe { ::into_iterator_rust_golden::ContainerWithInherentBegin::begin(__self) }
}
const _: () = assert!(
    ::core::mem::offset_of!(::into_iterator_rust_golden::ContainerWithInherentBegin, data) == 0
);
const _: () =
    assert!(::core::mem::size_of::<::into_iterator_rust_golden::ContainerWithRefIntoIter>() == 8);
const _: () =
    assert!(::core::mem::align_of::<::into_iterator_rust_golden::ContainerWithRefIntoIter>() == 8);
const _: () = assert!(
    ::core::mem::offset_of!(::into_iterator_rust_golden::ContainerWithRefIntoIter, iter) == 0
);
const _: () = assert!(::core::mem::size_of::<::into_iterator_rust_golden::MoveOnlyIterator>() == 8);
const _: () =
    assert!(::core::mem::align_of::<::into_iterator_rust_golden::MoveOnlyIterator>() == 4);
const _: () =
    assert!(::core::mem::offset_of!(::into_iterator_rust_golden::MoveOnlyIterator, val) == 0);
const _: () =
    assert!(::core::mem::offset_of!(::into_iterator_rust_golden::MoveOnlyIterator, count) == 4);
const _: () = assert!(::core::mem::size_of::<::into_iterator_rust_golden::MoveOnlyPayload>() == 4);
const _: () = assert!(::core::mem::align_of::<::into_iterator_rust_golden::MoveOnlyPayload>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_mutating_umethod(
    __self: &'static mut ::into_iterator_rust_golden::MoveOnlyPayload,
) -> i32 {
    unsafe { ::into_iterator_rust_golden::MoveOnlyPayload::mutating_method(__self) }
}
const _: () =
    assert!(::core::mem::offset_of!(::into_iterator_rust_golden::MoveOnlyPayload, val) == 0);
const _: () = assert!(::core::mem::size_of::<::into_iterator_rust_golden::MyContainer>() == 12);
const _: () = assert!(::core::mem::align_of::<::into_iterator_rust_golden::MyContainer>() == 4);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_IntoIterator_uinto_uiter_uinto_uiterator_urust_ugolden_x0000003a_x0000003aMyContainer(
    __self: *mut ::into_iterator_rust_golden::MyContainer,
    __ret_ptr: __crubit::Return<::into_iterator_rust_golden::MyContainerIntoIter>,
) -> () {
    unsafe {
        let __self = __self.read();
        __ret_ptr.write(
            <::into_iterator_rust_golden::MyContainer as ::core::iter::IntoIterator>::into_iter(
                __self,
            ),
        );
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_IntoIterator_uinto_uiter_u_x00000026into_uiterator_urust_ugolden_x0000003a_x0000003aMyContainer(
    __self: &'static ::into_iterator_rust_golden::MyContainer,
    __ret_ptr: __crubit::Return<::into_iterator_rust_golden::MyContainerIter<'static>>,
) -> () {
    unsafe {
        __ret_ptr.write(<&'static::into_iterator_rust_golden::MyContainer as::core::iter::IntoIterator>::into_iter(__self));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_IntoIterator_uinto_uiter_u_x00000026mut_x00000020into_uiterator_urust_ugolden_x0000003a_x0000003aMyContainer(
    __self: &'static mut ::into_iterator_rust_golden::MyContainer,
    __ret_ptr: __crubit::Return<::into_iterator_rust_golden::MyContainerIterMut<'static>>,
) -> () {
    unsafe {
        __ret_ptr.write(<&'static mut::into_iterator_rust_golden::MyContainer as::core::iter::IntoIterator>::into_iter(__self));
    }
}
const _: () = assert!(::core::mem::offset_of!(::into_iterator_rust_golden::MyContainer, data) == 0);
const _: () =
    assert!(::core::mem::size_of::<::into_iterator_rust_golden::MyContainerIntoIter>() == 24);
const _: () =
    assert!(::core::mem::align_of::<::into_iterator_rust_golden::MyContainerIntoIter>() == 8);
const _: () = assert!(::core::mem::size_of::<::into_iterator_rust_golden::MyContainerIter>() == 16);
const _: () = assert!(::core::mem::align_of::<::into_iterator_rust_golden::MyContainerIter>() == 8);
const _: () =
    assert!(::core::mem::size_of::<::into_iterator_rust_golden::MyContainerIterMut>() == 16);
const _: () =
    assert!(::core::mem::align_of::<::into_iterator_rust_golden::MyContainerIterMut>() == 8);
const _: () = assert!(::core::mem::size_of::<::into_iterator_rust_golden::MyIterator>() == 4);
const _: () = assert!(::core::mem::align_of::<::into_iterator_rust_golden::MyIterator>() == 4);
const _: () = assert!(::core::mem::offset_of!(::into_iterator_rust_golden::MyIterator, value) == 0);
const _: () = assert!(
    ::core::mem::size_of::<::into_iterator_rust_golden::NonIterableWithBeginEndFields>() == 12
);
const _: () = assert!(
    ::core::mem::align_of::<::into_iterator_rust_golden::NonIterableWithBeginEndFields>() == 4
);
const _: () = assert!(
    ::core::mem::offset_of!(::into_iterator_rust_golden::NonIterableWithBeginEndFields, begin) == 0
);
const _: () = assert!(
    ::core::mem::offset_of!(::into_iterator_rust_golden::NonIterableWithBeginEndFields, end) == 4
);
const _: () = assert!(
    ::core::mem::offset_of!(::into_iterator_rust_golden::NonIterableWithBeginEndFields, into_iter)
        == 8
);
const _: () =
    assert!(::core::mem::size_of::<::into_iterator_rust_golden::NonIterableWithBeginMethod>() == 4);
const _: () = assert!(
    ::core::mem::align_of::<::into_iterator_rust_golden::NonIterableWithBeginMethod>() == 4
);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_begin(
    __self: &'static ::into_iterator_rust_golden::NonIterableWithBeginMethod,
) -> i32 {
    unsafe { ::into_iterator_rust_golden::NonIterableWithBeginMethod::begin(__self) }
}
const _: () = assert!(
    ::core::mem::offset_of!(::into_iterator_rust_golden::NonIterableWithBeginMethod, x) == 0
);
const _: () = assert!(::core::mem::size_of::<::into_iterator_rust_golden::SimpleIntoIter>() == 4);
const _: () = assert!(::core::mem::align_of::<::into_iterator_rust_golden::SimpleIntoIter>() == 4);
const _: () =
    assert!(::core::mem::offset_of!(::into_iterator_rust_golden::SimpleIntoIter, val) == 0);
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_ucontainer(
    a: i32,
    b: i32,
    c: i32,
    __ret_ptr: __crubit::Return<::into_iterator_rust_golden::MyContainer>,
) -> () {
    unsafe {
        __ret_ptr.write(::into_iterator_rust_golden::make_container(a, b, c));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_uinherent_ucontainer(
    __ret_ptr: __crubit::Return<::into_iterator_rust_golden::ContainerWithInherentBegin>,
) -> () {
    unsafe {
        __ret_ptr.write(::into_iterator_rust_golden::make_inherent_container());
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_uiterator(
    value: i32,
    __ret_ptr: __crubit::Return<::into_iterator_rust_golden::MyIterator>,
) -> () {
    unsafe {
        __ret_ptr.write(::into_iterator_rust_golden::make_iterator(value));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_umove_uonly_uiterator(
    val: i32,
    count: i32,
    __ret_ptr: __crubit::Return<::into_iterator_rust_golden::MoveOnlyIterator>,
) -> () {
    unsafe {
        __ret_ptr.write(::into_iterator_rust_golden::make_move_only_iterator(val, count));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_make_uref_ucontainer(
    iter: &'static mut ::into_iterator_rust_golden::MyIterator,
    __ret_ptr: __crubit::Return<::into_iterator_rust_golden::ContainerWithRefIntoIter<'static>>,
) -> () {
    unsafe {
        __ret_ptr.write(::into_iterator_rust_golden::make_ref_container(iter));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_IntoIterator_uinto_uiter_uinto_uiterator_urust_ugolden_x0000003a_x0000003aContainerWithInherentBegin(
    __self: __crubit::ByPtr<::into_iterator_rust_golden::ContainerWithInherentBegin>,
    __ret_ptr: __crubit::Return<::into_iterator_rust_golden::SimpleIntoIter>,
) -> () {
    unsafe {
        let __self = __self.take();
        __ret_ptr.write(<::into_iterator_rust_golden::ContainerWithInherentBegin as::core::iter::IntoIterator>::into_iter(__self));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_IntoIterator_uinto_uiter_uinto_uiterator_urust_ugolden_x0000003a_x0000003aContainerWithRefIntoIter_x0000003c_x00000027a_x0000003e_u_x00000027a(
    __self: __crubit::ByPtr<::into_iterator_rust_golden::ContainerWithRefIntoIter<'static>>,
) -> &'static mut ::into_iterator_rust_golden::MyIterator {
    unsafe {
        let __self = __self.take();
        <::into_iterator_rust_golden::ContainerWithRefIntoIter<'static>as::core::iter::IntoIterator>::into_iter(__self)
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Iterator_unext_uinto_uiterator_urust_ugolden_x0000003a_x0000003aMoveOnlyIterator(
    __self: &'static mut ::into_iterator_rust_golden::MoveOnlyIterator,
    __ret_ptr: __crubit::Return<
        ::core::option::Option<::into_iterator_rust_golden::MoveOnlyPayload>,
    >,
) -> () {
    unsafe {
        __ret_ptr.write(
            <::into_iterator_rust_golden::MoveOnlyIterator as ::core::iter::Iterator>::next(__self),
        );
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_IntoIterator_uinto_uiter_uinto_uiterator_urust_ugolden_x0000003a_x0000003aMyContainer(
    __self: __crubit::ByPtr<::into_iterator_rust_golden::MyContainer>,
    __ret_ptr: __crubit::Return<::into_iterator_rust_golden::MyContainerIntoIter>,
) -> () {
    unsafe {
        let __self = __self.take();
        __ret_ptr.write(
            <::into_iterator_rust_golden::MyContainer as ::core::iter::IntoIterator>::into_iter(
                __self,
            ),
        );
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Iterator_unext_uinto_uiterator_urust_ugolden_x0000003a_x0000003aMyContainerIntoIter(
    __self: &'static mut ::into_iterator_rust_golden::MyContainerIntoIter,
    __ret_ptr: __crubit::Return<::core::option::Option<i32>>,
) -> () {
    unsafe {
        __ret_ptr.write(
            <::into_iterator_rust_golden::MyContainerIntoIter as ::core::iter::Iterator>::next(
                __self,
            ),
        );
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Iterator_unext_uinto_uiterator_urust_ugolden_x0000003a_x0000003aMyContainerIter_x0000003c_x00000027a_x0000003e_u_x00000027a(
    __self: &'static mut ::into_iterator_rust_golden::MyContainerIter<'static>,
    __ret_ptr: __crubit::Return<::core::option::Option<&'static i32>>,
) -> () {
    unsafe {
        __ret_ptr.write(
            <::into_iterator_rust_golden::MyContainerIter<'static> as ::core::iter::Iterator>::next(
                __self,
            ),
        );
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Iterator_unext_uinto_uiterator_urust_ugolden_x0000003a_x0000003aMyContainerIterMut_x0000003c_x00000027a_x0000003e_u_x00000027a(
    __self: &'static mut ::into_iterator_rust_golden::MyContainerIterMut<'static>,
    __ret_ptr: __crubit::Return<::core::option::Option<&'static mut i32>>,
) -> () {
    unsafe {
        __ret_ptr.write(<::into_iterator_rust_golden::MyContainerIterMut<'static>as::core::iter::Iterator>::next(__self));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Iterator_unext_uinto_uiterator_urust_ugolden_x0000003a_x0000003aMyIterator(
    __self: &'static mut ::into_iterator_rust_golden::MyIterator,
    __ret_ptr: __crubit::Return<::core::option::Option<i32>>,
) -> () {
    unsafe {
        __ret_ptr.write(<::into_iterator_rust_golden::MyIterator as ::core::iter::Iterator>::next(
            __self,
        ));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __crubit_thunk_Iterator_unext_uinto_uiterator_urust_ugolden_x0000003a_x0000003aSimpleIntoIter(
    __self: &'static mut ::into_iterator_rust_golden::SimpleIntoIter,
    __ret_ptr: __crubit::Return<::core::option::Option<i32>>,
) -> () {
    unsafe {
        __ret_ptr.write(
            <::into_iterator_rust_golden::SimpleIntoIter as ::core::iter::Iterator>::next(__self),
        );
    }
}
