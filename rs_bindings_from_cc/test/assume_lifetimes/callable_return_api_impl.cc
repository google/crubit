// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/assume_lifetimes:callable_return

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
#include "rs_bindings_from_cc/test/assume_lifetimes/callable_return.h"

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wthread-safety-analysis"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

extern "C" void
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF7IntViewRKiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::internal_any_invocable::TypeErasedState* state, int const& param_0,
    class IntView* out);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF7IntViewRKiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::internal_any_invocable::TypeErasedState* to,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::FunctionToCall operation) noexcept;

extern "C" void
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::internal_any_invocable::TypeErasedState* state, class IntView* out);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::internal_any_invocable::TypeErasedState* to,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::FunctionToCall operation) noexcept;

extern "C" void
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFNS0_IKF7IntViewvEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::internal_any_invocable::TypeErasedState* state, unsigned char* out);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFNS0_IKF7IntViewvEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::internal_any_invocable::TypeErasedState* to,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::FunctionToCall operation) noexcept;

extern "C" int
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFi7IntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::internal_any_invocable::TypeErasedState* state,
    class IntView* param_0);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFi7IntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::internal_any_invocable::TypeErasedState* to,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::FunctionToCall operation) noexcept;

extern "C" int
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFivEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::internal_any_invocable::TypeErasedState* state);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFivEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::internal_any_invocable::TypeErasedState* to,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::FunctionToCall operation) noexcept;

extern "C" void
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF7IntViewRKiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::AnyInvocable<class IntView(int const&) const>* f,
    int const& param_0, class IntView* out) {
  new (out) class IntView((*f)(param_0));
}
extern "C" void
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::AnyInvocable<class IntView() const>* f, class IntView* out) {
  new (out) class IntView((*f)());
}
extern "C" void
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFNS0_IKF7IntViewvEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::AnyInvocable<class absl::AnyInvocable<class IntView() const>()
                             const>* f,
    unsigned char* out) {
  ::crubit::internal::Encode(
      ::crubit::AnyInvocableAbi<class IntView() const>(
          [](::absl::internal_any_invocable::TypeErasedState* to,
             ::absl::internal_any_invocable::TypeErasedState* from,
             ::absl::internal_any_invocable::FunctionToCall
                 operation) noexcept {
            __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
                to, from, operation);
          },
          [](::absl::internal_any_invocable::TypeErasedState* state) noexcept
              -> class IntView {
            ::crubit::Slot<class IntView> out;
            __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
                state, out.Get());
            return std::move(out).AssumeInitAndTakeValue();
          }),
      out, (*f)());
}
extern "C" int
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFi7IntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::AnyInvocable<int(class IntView) const>* f, class IntView* param_0) {
  return (*f)(::crubit::UnsafeTakeValue(param_0));
}
extern "C" int
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFivEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
    ::absl::AnyInvocable<int() const>* f) {
  return (*f)();
}
static_assert(CRUBIT_SIZEOF(class IntView) == 8);
static_assert(alignof(class IntView) == 8);

extern "C" void __rust_thunk___ZN7IntViewC1ERKi(class IntView* __this,
                                                int const* value) {
  crubit::construct_at(__this, *value);
}

extern "C" int __rust_thunk___ZNK7IntView3GetEv(class IntView const* __this) {
  return __this->Get();
}

static_assert((int (::IntView::*)() const) & ::IntView::Get);

extern "C" void __rust_thunk___Z17MakeIntViewGetterv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::AnyInvocableAbi<class IntView() const>::kSize,
      __return_abi_buffer);
  ::crubit::AnyInvocableAbi<class IntView() const>(
      [](::absl::internal_any_invocable::TypeErasedState* to,
         ::absl::internal_any_invocable::TypeErasedState* from,
         ::absl::internal_any_invocable::FunctionToCall operation) noexcept {
        __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            to, from, operation);
      },
      [](::absl::internal_any_invocable::TypeErasedState* state) noexcept
          -> class IntView {
        ::crubit::Slot<class IntView> out;
        __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            state, out.Get());
        return std::move(out).AssumeInitAndTakeValue();
      })
      .Encode(MakeIntViewGetter(), __return_encoder);
}

static_assert((class absl::AnyInvocable<class IntView() const> (*)()) &
              ::MakeIntViewGetter);

extern "C" void __rust_thunk___Z23MakeNestedIntViewGetterv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::AnyInvocableAbi<
          class absl::AnyInvocable<class IntView() const>() const>::kSize,
      __return_abi_buffer);
  ::crubit::AnyInvocableAbi<class absl::AnyInvocable<class IntView() const>()
                                const>(
      [](::absl::internal_any_invocable::TypeErasedState* to,
         ::absl::internal_any_invocable::TypeErasedState* from,
         ::absl::internal_any_invocable::FunctionToCall operation) noexcept {
        __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFNS0_IKF7IntViewvEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            to, from, operation);
      },
      [](::absl::internal_any_invocable::TypeErasedState* state) noexcept
          -> class absl::AnyInvocable<class IntView() const> {
        unsigned char
            out[::crubit::AnyInvocableAbi<class IntView() const>::kSize];
        __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFNS0_IKF7IntViewvEEEvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            state, out);
        return ::crubit::internal::Decode<
            ::crubit::AnyInvocableAbi<class IntView() const>>(
            ::crubit::AnyInvocableAbi<class IntView() const>(
                [](::absl::internal_any_invocable::TypeErasedState* to,
                   ::absl::internal_any_invocable::TypeErasedState* from,
                   ::absl::internal_any_invocable::FunctionToCall
                       operation) noexcept {
                  __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
                      to, from, operation);
                },
                [](::absl::internal_any_invocable::TypeErasedState*
                       state) noexcept -> class IntView {
                  ::crubit::Slot<class IntView> out;
                  __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
                      state, out.Get());
                  return std::move(out).AssumeInitAndTakeValue();
                }),
            out);
      })
      .Encode(MakeNestedIntViewGetter(), __return_encoder);
}

static_assert(
    (class absl::AnyInvocable<class absl::AnyInvocable<class IntView() const>()
                                  const> (*)()) &
    ::MakeNestedIntViewGetter);

extern "C" void __rust_thunk___Z17MakeIntViewReaderv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::AnyInvocableAbi<int(class IntView) const>::kSize,
      __return_abi_buffer);
  ::crubit::AnyInvocableAbi<int(class IntView) const>(
      [](::absl::internal_any_invocable::TypeErasedState* to,
         ::absl::internal_any_invocable::TypeErasedState* from,
         ::absl::internal_any_invocable::FunctionToCall operation) noexcept {
        __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFi7IntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            to, from, operation);
      },
      [](::absl::internal_any_invocable::TypeErasedState* state,
         ::absl::internal_any_invocable::ForwardedParameterType<class IntView>
             param_0) noexcept -> int {
        ::crubit::Slot<class IntView> stack_param_0(std::move(param_0));
        return __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFi7IntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            state, stack_param_0.Get());
      })
      .Encode(MakeIntViewReader(), __return_encoder);
}

static_assert((class absl::AnyInvocable<int(class IntView) const> (*)()) &
              ::MakeIntViewReader);

extern "C" void __rust_thunk___Z13MakeIntGetterv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::AnyInvocableAbi<int() const>::kSize, __return_abi_buffer);
  ::crubit::AnyInvocableAbi<int() const>(
      [](::absl::internal_any_invocable::TypeErasedState* to,
         ::absl::internal_any_invocable::TypeErasedState* from,
         ::absl::internal_any_invocable::FunctionToCall operation) noexcept {
        __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFivEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            to, from, operation);
      },
      [](::absl::internal_any_invocable::TypeErasedState* state) noexcept
          -> int {
        return __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFivEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            state);
      })
      .Encode(MakeIntGetter(), __return_encoder);
}

static_assert((class absl::AnyInvocable<int() const> (*)()) & ::MakeIntGetter);

extern "C" void __rust_thunk___Z10MakeViewOfv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::AnyInvocableAbi<class IntView(int const&) const>::kSize,
      __return_abi_buffer);
  ::crubit::AnyInvocableAbi<class IntView(int const&) const>(
      [](::absl::internal_any_invocable::TypeErasedState* to,
         ::absl::internal_any_invocable::TypeErasedState* from,
         ::absl::internal_any_invocable::FunctionToCall operation) noexcept {
        __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF7IntViewRKiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            to, from, operation);
      },
      [](::absl::internal_any_invocable::TypeErasedState* state,
         ::absl::internal_any_invocable::ForwardedParameterType<int const&>
             param_0) noexcept -> class IntView {
        ::crubit::Slot<class IntView> out;
        __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF7IntViewRKiEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            state, param_0, out.Get());
        return std::move(out).AssumeInitAndTakeValue();
      })
      .Encode(MakeViewOf(), __return_encoder);
}

static_assert(
    (class absl::AnyInvocable<class IntView(const int&) const> (*)()) &
    ::MakeViewOf);

static_assert(CRUBIT_SIZEOF(class IntViewSource) == 4);
static_assert(alignof(class IntViewSource) == 4);

extern "C" void __rust_thunk___ZN13IntViewSourceC1Ei(
    class IntViewSource* __this, int value) {
  crubit::construct_at(__this, value);
}

extern "C" void __rust_thunk___ZNK13IntViewSource6GetterEv(
    unsigned char* __return_abi_buffer, class IntViewSource const* __this) {
  ::crubit::Encoder __return_encoder(
      ::crubit::AnyInvocableAbi<class IntView() const>::kSize,
      __return_abi_buffer);
  ::crubit::AnyInvocableAbi<class IntView() const>(
      [](::absl::internal_any_invocable::TypeErasedState* to,
         ::absl::internal_any_invocable::TypeErasedState* from,
         ::absl::internal_any_invocable::FunctionToCall operation) noexcept {
        __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            to, from, operation);
      },
      [](::absl::internal_any_invocable::TypeErasedState* state) noexcept
          -> class IntView {
        ::crubit::Slot<class IntView> out;
        __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKF7IntViewvEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5freturn(
            state, out.Get());
        return std::move(out).AssumeInitAndTakeValue();
      })
      .Encode(__this->Getter(), __return_encoder);
}

static_assert((class absl::AnyInvocable<class IntView() const> (
                  ::IntViewSource::*)() const) &
              ::IntViewSource::Getter);

#pragma clang diagnostic pop
