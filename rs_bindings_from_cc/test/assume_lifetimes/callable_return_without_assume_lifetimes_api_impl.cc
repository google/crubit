// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/assume_lifetimes:callable_return_without_assume_lifetimes

#include "support/bridge.h"
#include "support/internal/cxx20_backports.h"
#include "support/internal/offsetof.h"
#include "support/internal/sizeof.h"
#include "support/internal/slot.h"
#include "support/rs/dyn_callable.h"

#include <cstddef>
#include <memory>
#include <utility>

#include "absl/functional/any_invocable_crubit_abi.h"

// Public headers of the C++ library being wrapped.
#include "rs_bindings_from_cc/test/assume_lifetimes/callable_return_without_assume_lifetimes.h"

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wthread-safety-analysis"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

extern "C" void
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
    ::absl::internal_any_invocable::TypeErasedState* state, class IntView* out);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
    ::absl::internal_any_invocable::FunctionToCall operation,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::TypeErasedState* to) noexcept;

extern "C" void
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
    ::absl::internal_any_invocable::TypeErasedState* state,
    ::std::__u::string_view* out);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
    ::absl::internal_any_invocable::FunctionToCall operation,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::TypeErasedState* to) noexcept;

extern "C" void
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
    ::absl::AnyInvocable<class IntView() const>* f, class IntView* out) {
  new (out) class IntView((*f)());
}
extern "C" void
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
    ::absl::AnyInvocable<::std::__u::string_view() const>* f,
    ::std::__u::string_view* out) {
  new (out)::std::__u::string_view((*f)());
}
extern "C" void __rust_thunk___Z39MakeIntViewGetterWithoutAssumeLifetimesv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::AnyInvocableAbi<class IntView() const>::kSize,
      __return_abi_buffer);
  ::crubit::AnyInvocableAbi<class IntView() const>(
      [](::absl::internal_any_invocable::FunctionToCall operation,
         ::absl::internal_any_invocable::TypeErasedState* from,
         ::absl::internal_any_invocable::TypeErasedState* to) noexcept {
        __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
            operation, from, to);
      },
      [](::absl::internal_any_invocable::TypeErasedState* state) noexcept
          -> class IntView {
        ::crubit::Slot<class IntView> out;
        __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
            state, out.Get());
        return std::move(out).AssumeInitAndTakeValue();
      })
      .Encode(MakeIntViewGetterWithoutAssumeLifetimes(), __return_encoder);
}

static_assert((class absl::AnyInvocable<class IntView() const> (*)()) &
              ::MakeIntViewGetterWithoutAssumeLifetimes);

extern "C" void __rust_thunk___Z42MakeStringViewGetterWithoutAssumeLifetimesv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::AnyInvocableAbi<::std::__u::string_view() const>::kSize,
      __return_abi_buffer);
  ::crubit::AnyInvocableAbi<::std::__u::string_view() const>(
      [](::absl::internal_any_invocable::FunctionToCall operation,
         ::absl::internal_any_invocable::TypeErasedState* from,
         ::absl::internal_any_invocable::TypeErasedState* to) noexcept {
        __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
            operation, from, to);
      },
      [](::absl::internal_any_invocable::TypeErasedState* state) noexcept
          -> ::std::__u::string_view {
        ::crubit::Slot<::std::__u::string_view> out;
        __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn_5fwithout_5fassume_5flifetimes(
            state, out.Get());
        return std::move(out).AssumeInitAndTakeValue();
      })
      .Encode(MakeStringViewGetterWithoutAssumeLifetimes(), __return_encoder);
}

static_assert((class absl::AnyInvocable<class std::basic_string_view<
                   char, struct std::char_traits<char>>() const> (*)()) &
              ::MakeStringViewGetterWithoutAssumeLifetimes);

static_assert(CRUBIT_SIZEOF(class std::reverse_iterator<const char*>) == 8);
static_assert(alignof(class std::reverse_iterator<const char*>) == 8);

extern "C" void __rust_thunk__63437433__ZNSt3__u16reverse_iteratorIPKcEC1Ev(
    class std::reverse_iterator<const char*>* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk__74a275ba__ZNSt3__u16reverse_iteratorIPKcEC1ES2_(
    class std::reverse_iterator<const char*>* __this, char const* __x) {
  crubit::construct_at(__this, __x);
}

extern "C" char const*
__rust_thunk__f4dcfab0__ZNKSt3__u16reverse_iteratorIPKcE4baseEv(
    class std::reverse_iterator<const char*> const* __this) {
  return __this->base();
}

static_assert((char const* (::std::reverse_iterator<const char*>::*)() const) &
              ::std::reverse_iterator<const char*>::base);

static_assert(CRUBIT_SIZEOF(class std::reverse_iterator<const wchar_t*>) == 8);
static_assert(alignof(class std::reverse_iterator<const wchar_t*>) == 8);

extern "C" void __rust_thunk__63437433__ZNSt3__u16reverse_iteratorIPKwEC1Ev(
    class std::reverse_iterator<const wchar_t*>* __this) {
  crubit::construct_at(__this);
}

#pragma clang diagnostic pop
