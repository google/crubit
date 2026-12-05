// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/golden:composable_bridging_cc

#include "support/bridge.h"
#include "support/internal/cxx20_backports.h"
#include "support/internal/offsetof.h"
#include "support/internal/sizeof.h"
#include "support/internal/slot.h"

#include <cstddef>
#include <memory>

// Public headers of the C++ library being wrapped.
#include "rs_bindings_from_cc/test/golden/composable_bridging.h"

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wthread-safety-analysis"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

static_assert(sizeof(struct StructWithBridgeField) == 1);
static_assert(alignof(struct StructWithBridgeField) == 1);
static_assert(CRUBIT_OFFSET_OF(bridge_field, struct StructWithBridgeField) ==
              0);

extern "C" void __rust_thunk___ZN21StructWithBridgeFieldC1Ev(
    struct StructWithBridgeField* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk___Z15ReturnCppStructv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(::crubit::CppStructAbi::kSize,
                                     __return_abi_buffer);
  ::crubit::CppStructAbi().Encode(ReturnCppStruct(), __return_encoder);
}

static_assert((struct CppStruct (*)()) & ::ReturnCppStruct);

extern "C" void __rust_thunk___Z13TakeCppStruct9CppStruct(
    const unsigned char* __param_0) {
  ::crubit::Decoder ____param_0_decoder(::crubit::CppStructAbi::kSize,
                                        __param_0);
  TakeCppStruct(::crubit::CppStructAbi().Decode(____param_0_decoder));
}

static_assert((void (*)(struct CppStruct)) & ::TakeCppStruct);

static_assert(CRUBIT_SIZEOF(struct Vec3) == 12);
static_assert(alignof(struct Vec3) == 4);
static_assert(CRUBIT_OFFSET_OF(x, struct Vec3) == 0);
static_assert(CRUBIT_OFFSET_OF(y, struct Vec3) == 4);
static_assert(CRUBIT_OFFSET_OF(z, struct Vec3) == 8);

extern "C" void __rust_thunk___ZN4Vec3C1Ev(struct Vec3* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk___Z16MakeOptionalVec3fffb(
    unsigned char* __return_abi_buffer, float x, float y, float z,
    bool is_present) {
  ::crubit::Encoder __return_encoder(
      ::crubit::MyOptionAbi<::crubit::TransmuteAbi<::Vec3>>::kSize,
      __return_abi_buffer);
  ::crubit::MyOptionAbi<::crubit::TransmuteAbi<::Vec3>>(
      ::crubit::TransmuteAbi<::Vec3>())
      .Encode(MakeOptionalVec3(x, y, z, is_present), __return_encoder);
}

static_assert((struct MyOption<struct Vec3> (*)(float, float, float, bool)) &
              ::MakeOptionalVec3);

extern "C" void __rust_thunk___Z11MapMultiply8MyOptionI4Vec3Ef(
    unsigned char* __return_abi_buffer, const unsigned char* v, float factor) {
  ::crubit::Decoder __v_decoder(
      ::crubit::MyOptionAbi<::crubit::TransmuteAbi<::Vec3>>::kSize, v);
  ::crubit::Encoder __return_encoder(
      ::crubit::MyOptionAbi<::crubit::TransmuteAbi<::Vec3>>::kSize,
      __return_abi_buffer);
  ::crubit::MyOptionAbi<::crubit::TransmuteAbi<::Vec3>>(
      ::crubit::TransmuteAbi<::Vec3>())
      .Encode(MapMultiply(::crubit::MyOptionAbi<::crubit::TransmuteAbi<::Vec3>>(
                              ::crubit::TransmuteAbi<::Vec3>())
                              .Decode(__v_decoder),
                          factor),
              __return_encoder);
}

static_assert((struct MyOption<struct Vec3> (*)(struct MyOption<struct Vec3>,
                                                float)) &
              ::MapMultiply);

extern "C" void __rust_thunk___Z14MakeMyI8Structv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::MyOptionAbi<::crubit::TransmuteAbi<::MyI8Struct>>::kSize,
      __return_abi_buffer);
  ::crubit::MyOptionAbi<::crubit::TransmuteAbi<::MyI8Struct>>(
      ::crubit::TransmuteAbi<::MyI8Struct>())
      .Encode(MakeMyI8Struct(), __return_encoder);
}

static_assert((struct MyOption<struct MyI8Struct> (*)()) & ::MakeMyI8Struct);

static_assert((void (*)(::rs::SliceRef<::std::__u::string_view>)) &
              ::InspectStringViews);

extern "C" void __rust_thunk___Z12MaybeVoidPtrv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::MyOptionAbi<::crubit::TransmuteAbi<void*>>::kSize,
      __return_abi_buffer);
  ::crubit::MyOptionAbi<::crubit::TransmuteAbi<void*>>(
      ::crubit::TransmuteAbi<void*>())
      .Encode(MaybeVoidPtr(), __return_encoder);
}

static_assert((struct MyOption<void*> (*)()) & ::MaybeVoidPtr);

extern "C" void
__rust_thunk___Z40AcceptsSliceAndReturnsStatusErrorIfEmptyN2rs8SliceRefIKiEE(
    unsigned char* __return_abi_buffer, ::rs::SliceRef<const int> slice) {
  ::crubit::Encoder __return_encoder(
      ::crubit::MyOptionAbi<
          ::crubit::TransmuteAbi<::rs_std::SliceRef<const int>>>::kSize,
      __return_abi_buffer);
  ::crubit::MyOptionAbi<::crubit::TransmuteAbi<::rs_std::SliceRef<const int>>>(
      ::crubit::TransmuteAbi<::rs_std::SliceRef<const int>>())
      .Encode(AcceptsSliceAndReturnsStatusErrorIfEmpty(slice),
              __return_encoder);
}

static_assert((struct MyOption<class rs::SliceRef<const int>> (*)(
                  ::rs::SliceRef<const int>)) &
              ::AcceptsSliceAndReturnsStatusErrorIfEmpty);

extern "C" void __rust_thunk___Z16ReturnsCStrArrayv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::MyOptionAbi<::crubit::TransmuteAbi<char const**>>::kSize,
      __return_abi_buffer);
  ::crubit::MyOptionAbi<::crubit::TransmuteAbi<char const**>>(
      ::crubit::TransmuteAbi<char const**>())
      .Encode(ReturnsCStrArray(), __return_encoder);
}

static_assert((struct MyOption<const char**> (*)()) & ::ReturnsCStrArray);

extern "C" void __rust_thunk___Z40ReturnsDefaultEnumInComposableBridgeTypev(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::MyOptionAbi<::crubit::TransmuteAbi<::DefaultEnum>>::kSize,
      __return_abi_buffer);
  ::crubit::MyOptionAbi<::crubit::TransmuteAbi<::DefaultEnum>>(
      ::crubit::TransmuteAbi<::DefaultEnum>())
      .Encode(ReturnsDefaultEnumInComposableBridgeType(), __return_encoder);
}

static_assert((struct MyOption<enum DefaultEnum> (*)()) &
              ::ReturnsDefaultEnumInComposableBridgeType);

extern "C" void __rust_thunk___Z36ReturnsI64EnumInComposableBridgeTypev(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::MyOptionAbi<::crubit::TransmuteAbi<::I64Enum>>::kSize,
      __return_abi_buffer);
  ::crubit::MyOptionAbi<::crubit::TransmuteAbi<::I64Enum>>(
      ::crubit::TransmuteAbi<::I64Enum>())
      .Encode(ReturnsI64EnumInComposableBridgeType(), __return_encoder);
}

static_assert((struct MyOption<enum I64Enum> (*)()) &
              ::ReturnsI64EnumInComposableBridgeType);

extern "C" void __rust_thunk___Z44ReturnsEnumInNamespaceInComposableBridgeTypev(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::MyOptionAbi<
          ::crubit::TransmuteAbi<::some_namespace::EnumInNamespace>>::kSize,
      __return_abi_buffer);
  ::crubit::MyOptionAbi<
      ::crubit::TransmuteAbi<::some_namespace::EnumInNamespace>>(
      ::crubit::TransmuteAbi<::some_namespace::EnumInNamespace>())
      .Encode(ReturnsEnumInNamespaceInComposableBridgeType(), __return_encoder);
}

static_assert((struct MyOption<enum some_namespace::EnumInNamespace> (*)()) &
              ::ReturnsEnumInNamespaceInComposableBridgeType);

static_assert(CRUBIT_SIZEOF(class std::reverse_iterator<const char*>) == 8);
static_assert(alignof(class std::reverse_iterator<const char*>) == 8);

extern "C" void __rust_thunk__6f1233e9__ZNSt3__u16reverse_iteratorIPKcEC1Ev(
    class std::reverse_iterator<const char*>* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk__f97bcfea__ZNSt3__u16reverse_iteratorIPKcEC1ES2_(
    class std::reverse_iterator<const char*>* __this, char const* __x) {
  crubit::construct_at(__this, __x);
}

extern "C" char const*
__rust_thunk__91e2ce8a__ZNKSt3__u16reverse_iteratorIPKcE4baseEv(
    class std::reverse_iterator<const char*> const* __this) {
  return __this->base();
}

static_assert((char const* (::std::reverse_iterator<const char*>::*)() const) &
              ::std::reverse_iterator<const char*>::base);

static_assert(CRUBIT_SIZEOF(class std::reverse_iterator<const wchar_t*>) == 8);
static_assert(alignof(class std::reverse_iterator<const wchar_t*>) == 8);

extern "C" void __rust_thunk__6f1233e9__ZNSt3__u16reverse_iteratorIPKwEC1Ev(
    class std::reverse_iterator<const wchar_t*>* __this) {
  crubit::construct_at(__this);
}

#pragma clang diagnostic pop
