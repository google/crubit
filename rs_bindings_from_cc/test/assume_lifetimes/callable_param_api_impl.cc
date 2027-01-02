// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

// Automatically @generated Rust bindings for the following C++ target:
// //rs_bindings_from_cc/test/assume_lifetimes:callable_param

#include "support/bridge.h"
#include "support/internal/cxx20_backports.h"
#include "support/internal/offsetof.h"
#include "support/internal/sizeof.h"
#include "support/internal/slot.h"
#include "support/rs/dyn_callable.h"

#include <cstddef>
#include <memory>

#include "absl/functional/any_invocable_crubit_abi.h"

// Public headers of the C++ library being wrapped.
#include "rs_bindings_from_cc/test/assume_lifetimes/callable_param.h"

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wthread-safety-analysis"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

extern "C" int
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::internal_any_invocable::TypeErasedState* state,
    class ParamIntView* param_0);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::internal_any_invocable::FunctionToCall operation,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::TypeErasedState* to) noexcept;

extern "C" int
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::internal_any_invocable::TypeErasedState* state,
    ::std::__u::string_view* param_0);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::internal_any_invocable::FunctionToCall operation,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::TypeErasedState* to) noexcept;

extern "C" int
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u8optionalI12ParamIntViewEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::internal_any_invocable::TypeErasedState* state,
    class std::optional<class ParamIntView>* param_0);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u8optionalI12ParamIntViewEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::internal_any_invocable::FunctionToCall operation,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::TypeErasedState* to) noexcept;

extern "C" int
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::internal_any_invocable::TypeErasedState* state,
    struct UnpinBox const& param_0);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::internal_any_invocable::FunctionToCall operation,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::TypeErasedState* to) noexcept;

extern "C" void
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFvR15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::internal_any_invocable::TypeErasedState* state,
    class NonUnpinBuilder& param_0);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFvR15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::internal_any_invocable::FunctionToCall operation,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::TypeErasedState* to) noexcept;

extern "C" void
__crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::internal_any_invocable::TypeErasedState* state,
    struct UnpinBox& param_0);
extern "C" void
__crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::internal_any_invocable::FunctionToCall operation,
    ::absl::internal_any_invocable::TypeErasedState* from,
    ::absl::internal_any_invocable::TypeErasedState* to) noexcept;

extern "C" int
__crubit_invoker___CcTemplateInstN4absl11FunctionRefIFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    const unsigned char* state, class ParamIntView* param_0);

extern "C" int
__crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiNS_4SpanIKiEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    const unsigned char* state, class absl::Span<const int>* param_0);

extern "C" int
__crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    const unsigned char* state, ::std::__u::string_view* param_0);

extern "C" int
__crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiR15ThreadSafeStoreEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    const unsigned char* state, class ThreadSafeStore& param_0);

extern "C" int
__crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiRK12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    const unsigned char* state, class ParamIntView const& param_0);

extern "C" int
__crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiRK15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    const unsigned char* state, class NonUnpinBuilder const& param_0);

extern "C" int
__crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiRK15ThreadSafeStoreEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    const unsigned char* state, class ThreadSafeStore const& param_0);

extern "C" int
__crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    const unsigned char* state, struct UnpinBox const& param_0);

extern "C" void
__crubit_invoker___CcTemplateInstN4absl11FunctionRefIFvR15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    const unsigned char* state, class NonUnpinBuilder& param_0);

extern "C" void
__crubit_invoker___CcTemplateInstN4absl11FunctionRefIFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    const unsigned char* state, struct UnpinBox& param_0);

extern "C" void
__crubit_invoker___CcTemplateInstN4absl11FunctionRefIFvRK16IncompleteTargetEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    const unsigned char* state, IncompleteTarget const& param_0);

extern "C" int
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::AnyInvocable<int(class ParamIntView) const>* f,
    class ParamIntView* param_0) {
  return (*f)(::crubit::UnsafeTakeValue(param_0));
}
extern "C" int
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::AnyInvocable<int(::std::__u::string_view) const>* f,
    ::std::__u::string_view* param_0) {
  return (*f)(::crubit::UnsafeTakeValue(param_0));
}
extern "C" int
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u8optionalI12ParamIntViewEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::AnyInvocable<int(class std::optional<class ParamIntView>) const>* f,
    class std::optional<class ParamIntView>* param_0) {
  return (*f)(::crubit::UnsafeTakeValue(param_0));
}
extern "C" int
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::AnyInvocable<int(struct UnpinBox const&) const>* f,
    struct UnpinBox const& param_0) {
  return (*f)(param_0);
}
extern "C" void
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFvR15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::AnyInvocable<void(class NonUnpinBuilder&) const>* f,
    class NonUnpinBuilder& param_0) {
  (*f)(param_0);
}
extern "C" void
__crubit_invoke_any_invocable___CcTemplateInstN4absl12AnyInvocableIKFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
    ::absl::AnyInvocable<void(struct UnpinBox&) const>* f,
    struct UnpinBox& param_0) {
  (*f)(param_0);
}
static_assert(CRUBIT_SIZEOF(struct UnpinBox) == 4);
static_assert(alignof(struct UnpinBox) == 4);
static_assert(CRUBIT_OFFSET_OF(value, struct UnpinBox) == 0);

extern "C" void __rust_thunk___ZN8UnpinBoxC1Ev(struct UnpinBox* __this) {
  crubit::construct_at(__this);
}

static_assert(CRUBIT_SIZEOF(class NonUnpinBuilder) == 4);
static_assert(alignof(class NonUnpinBuilder) == 4);

extern "C" void __rust_thunk___ZN15NonUnpinBuilderC1Ei(
    class NonUnpinBuilder* __this, int value) {
  crubit::construct_at(__this, value);
}

extern "C" void __rust_thunk___ZN15NonUnpinBuilder8SetValueEi(
    class NonUnpinBuilder* __this, int value) {
  __this->SetValue(value);
}

static_assert((void (::NonUnpinBuilder::*)(int)) & ::NonUnpinBuilder::SetValue);

extern "C" int __rust_thunk___ZNK15NonUnpinBuilder5valueEv(
    class NonUnpinBuilder const* __this) {
  return __this->value();
}

static_assert((int (::NonUnpinBuilder::*)() const) & ::NonUnpinBuilder::value);

static_assert(CRUBIT_SIZEOF(class ParamIntView) == 8);
static_assert(alignof(class ParamIntView) == 8);

extern "C" void __rust_thunk___ZN12ParamIntViewC1ERKi(
    class ParamIntView* __this, int const* value) {
  crubit::construct_at(__this, *value);
}

extern "C" int __rust_thunk___ZNK12ParamIntView3GetEv(
    class ParamIntView const* __this) {
  return __this->Get();
}

static_assert((int (::ParamIntView::*)() const) & ::ParamIntView::Get);

static_assert(CRUBIT_SIZEOF(class ThreadSafeStore) == 4);
static_assert(alignof(class ThreadSafeStore) == 4);

extern "C" void __rust_thunk___ZN15ThreadSafeStoreC1ERKS_(
    class ThreadSafeStore* __this, class ThreadSafeStore const* __param_0) {
  crubit::construct_at(__this, *__param_0);
}

extern "C" void __rust_thunk___ZN15ThreadSafeStoreC1EOS_(
    class ThreadSafeStore* __this, class ThreadSafeStore* __param_0) {
  crubit::construct_at(__this, std::move(*__param_0));
}

extern "C" class ThreadSafeStore* __rust_thunk___ZN15ThreadSafeStoreaSERKS_(
    class ThreadSafeStore* __this, class ThreadSafeStore const* __param_0) {
  return std::addressof(__this->operator=(*__param_0));
}

static_assert((class ThreadSafeStore &
               (::ThreadSafeStore::*)(class ThreadSafeStore const&)) &
              ::ThreadSafeStore::operator=);

extern "C" class ThreadSafeStore* __rust_thunk___ZN15ThreadSafeStoreaSEOS_(
    class ThreadSafeStore* __this, class ThreadSafeStore* __param_0) {
  return std::addressof(__this->operator=(std::move(*__param_0)));
}

static_assert((class ThreadSafeStore &
               (::ThreadSafeStore::*)(class ThreadSafeStore&&)) &
              ::ThreadSafeStore::operator=);

extern "C" void __rust_thunk___ZN15ThreadSafeStoreC1Ei(
    class ThreadSafeStore* __this, int value) {
  crubit::construct_at(__this, value);
}

extern "C" int __rust_thunk___ZNK15ThreadSafeStore8GetValueEv(
    class ThreadSafeStore const* __this) {
  return __this->GetValue();
}

static_assert((int (::ThreadSafeStore::*)() const) &
              ::ThreadSafeStore::GetValue);

extern "C" int __rust_thunk___ZN15ThreadSafeStore9AddAndGetEi(
    class ThreadSafeStore* __this, int delta) {
  return __this->AddAndGet(delta);
}

static_assert((int (::ThreadSafeStore::*)(int)) & ::ThreadSafeStore::AddAndGet);

extern "C" int
__rust_thunk___Z26MutateUnpinWithFunctionRefiN4absl11FunctionRefIFvR8UnpinBoxEEE(
    int initial, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::CallableRefAbi<
          ::absl::FunctionRef<void(struct UnpinBox&)>>::kSize,
      f);
  return MutateUnpinWithFunctionRef(
      initial,
      ::crubit::CallableRefAbi<::absl::FunctionRef<void(
          struct UnpinBox&)>>([](const void* state)
                                  -> ::absl::FunctionRef<void(
                                      struct UnpinBox&)> {
        static constexpr auto kInvoker =
            +[](const unsigned char* state,
                struct UnpinBox& param_0) noexcept -> void {
          __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
              state, param_0);
        };
        return ::absl::FunctionRef<void(struct UnpinBox&)>(
            ::absl::nontype<kInvoker>,
            static_cast<const unsigned char*>(state));
      }).Decode(__f_decoder));
}

static_assert((int (*)(int, class absl::FunctionRef<void(struct UnpinBox&)>)) &
              ::MutateUnpinWithFunctionRef);

extern "C" int
__rust_thunk___Z24ReadUnpinWithFunctionRefiN4absl11FunctionRefIFiRK8UnpinBoxEEE(
    int value, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::CallableRefAbi<
          ::absl::FunctionRef<int(struct UnpinBox const&)>>::kSize,
      f);
  return ReadUnpinWithFunctionRef(
      value,
      ::crubit::CallableRefAbi<::absl::FunctionRef<int(
          struct UnpinBox const&)>>([](const void* state)
                                        -> ::absl::FunctionRef<int(
                                            struct UnpinBox const&)> {
        static constexpr auto kInvoker =
            +[](const unsigned char* state,
                struct UnpinBox const& param_0) noexcept -> int {
          return __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
              state, param_0);
        };
        return ::absl::FunctionRef<int(struct UnpinBox const&)>(
            ::absl::nontype<kInvoker>,
            static_cast<const unsigned char*>(state));
      }).Decode(__f_decoder));
}

static_assert((int (*)(int,
                       class absl::FunctionRef<int(const struct UnpinBox&)>)) &
              ::ReadUnpinWithFunctionRef);

extern "C" int
__rust_thunk___Z28BuildNonUnpinWithFunctionRefiN4absl11FunctionRefIFvR15NonUnpinBuilderEEE(
    int initial, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::CallableRefAbi<
          ::absl::FunctionRef<void(class NonUnpinBuilder&)>>::kSize,
      f);
  return BuildNonUnpinWithFunctionRef(
      initial,
      ::crubit::CallableRefAbi<::absl::FunctionRef<void(
          class NonUnpinBuilder&)>>([](const void* state)
                                        -> ::absl::FunctionRef<void(
                                            class NonUnpinBuilder&)> {
        static constexpr auto kInvoker =
            +[](const unsigned char* state,
                class NonUnpinBuilder& param_0) noexcept -> void {
          __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFvR15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
              state, param_0);
        };
        return ::absl::FunctionRef<void(class NonUnpinBuilder&)>(
            ::absl::nontype<kInvoker>,
            static_cast<const unsigned char*>(state));
      }).Decode(__f_decoder));
}

static_assert((int (*)(int,
                       class absl::FunctionRef<void(class NonUnpinBuilder&)>)) &
              ::BuildNonUnpinWithFunctionRef);

extern "C" int
__rust_thunk___Z27ReadNonUnpinWithFunctionRefiN4absl11FunctionRefIFiRK15NonUnpinBuilderEEE(
    int value, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::CallableRefAbi<
          ::absl::FunctionRef<int(class NonUnpinBuilder const&)>>::kSize,
      f);
  return ReadNonUnpinWithFunctionRef(
      value,
      ::crubit::CallableRefAbi<::absl::FunctionRef<int(
          class NonUnpinBuilder const&)>>([](const void* state)
                                              -> ::absl::FunctionRef<int(
                                                  class
                                                  NonUnpinBuilder const&)> {
        static constexpr auto kInvoker =
            +[](const unsigned char* state,
                class NonUnpinBuilder const& param_0) noexcept -> int {
          return __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiRK15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
              state, param_0);
        };
        return ::absl::FunctionRef<int(class NonUnpinBuilder const&)>(
            ::absl::nontype<kInvoker>,
            static_cast<const unsigned char*>(state));
      }).Decode(__f_decoder));
}

static_assert(
    (int (*)(int, class absl::FunctionRef<int(const class NonUnpinBuilder&)>)) &
    ::ReadNonUnpinWithFunctionRef);

extern "C" int
__rust_thunk___Z27MutateUnpinWithAnyInvocableiN4absl12AnyInvocableIKFvR8UnpinBoxEEE(
    int initial, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::AnyInvocableAbi<void(struct UnpinBox&) const>::kSize, f);
  return MutateUnpinWithAnyInvocable(
      initial,
      ::crubit::AnyInvocableAbi<void(struct UnpinBox&) const>(
          [](::absl::internal_any_invocable::FunctionToCall operation,
             ::absl::internal_any_invocable::TypeErasedState* from,
             ::absl::internal_any_invocable::TypeErasedState* to) noexcept {
            __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                operation, from, to);
          },
          [](::absl::internal_any_invocable::TypeErasedState* state,
             ::absl::internal_any_invocable::ForwardedParameterType<
                 struct UnpinBox&>
                 param_0) noexcept -> void {
            __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                state, param_0);
          })
          .Decode(__f_decoder));
}

static_assert(
    (int (*)(int, class absl::AnyInvocable<void(struct UnpinBox&) const>)) &
    ::MutateUnpinWithAnyInvocable);

extern "C" int
__rust_thunk___Z25ReadUnpinWithAnyInvocableiN4absl12AnyInvocableIKFiRK8UnpinBoxEEE(
    int value, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::AnyInvocableAbi<int(struct UnpinBox const&) const>::kSize, f);
  return ReadUnpinWithAnyInvocable(
      value,
      ::crubit::AnyInvocableAbi<int(struct UnpinBox const&) const>(
          [](::absl::internal_any_invocable::FunctionToCall operation,
             ::absl::internal_any_invocable::TypeErasedState* from,
             ::absl::internal_any_invocable::TypeErasedState* to) noexcept {
            __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                operation, from, to);
          },
          [](::absl::internal_any_invocable::TypeErasedState* state,
             ::absl::internal_any_invocable::ForwardedParameterType<
                 struct UnpinBox const&>
                 param_0) noexcept -> int {
            return __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                state, param_0);
          })
          .Decode(__f_decoder));
}

static_assert(
    (int (*)(int,
             class absl::AnyInvocable<int(const struct UnpinBox&) const>)) &
    ::ReadUnpinWithAnyInvocable);

extern "C" int
__rust_thunk___Z29BuildNonUnpinWithAnyInvocableiN4absl12AnyInvocableIKFvR15NonUnpinBuilderEEE(
    int initial, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::AnyInvocableAbi<void(class NonUnpinBuilder&) const>::kSize, f);
  return BuildNonUnpinWithAnyInvocable(
      initial,
      ::crubit::AnyInvocableAbi<void(class NonUnpinBuilder&) const>(
          [](::absl::internal_any_invocable::FunctionToCall operation,
             ::absl::internal_any_invocable::TypeErasedState* from,
             ::absl::internal_any_invocable::TypeErasedState* to) noexcept {
            __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFvR15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                operation, from, to);
          },
          [](::absl::internal_any_invocable::TypeErasedState* state,
             ::absl::internal_any_invocable::ForwardedParameterType<
                 class NonUnpinBuilder&>
                 param_0) noexcept -> void {
            __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFvR15NonUnpinBuilderEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                state, param_0);
          })
          .Decode(__f_decoder));
}

static_assert(
    (int (*)(int,
             class absl::AnyInvocable<void(class NonUnpinBuilder&) const>)) &
    ::BuildNonUnpinWithAnyInvocable);

extern "C" int
__rust_thunk___Z29WithAbslStringViewFunctionRefN4absl11FunctionRefIFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE(
    const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::CallableRefAbi<
          ::absl::FunctionRef<int(::std::__u::string_view)>>::kSize,
      f);
  return WithAbslStringViewFunctionRef(
      ::crubit::CallableRefAbi<::absl::FunctionRef<int(
          ::std::__u::string_view)>>([](const void* state)
                                         -> ::absl::FunctionRef<int(
                                             ::std::__u::string_view)> {
        static constexpr auto kInvoker =
            +[](const unsigned char* state,
                ::std::__u::string_view param_0) noexcept -> int {
          ::crubit::Slot<::std::__u::string_view> stack_param_0(
              std::move(param_0));
          return __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
              state, stack_param_0.Get());
        };
        return ::absl::FunctionRef<int(::std::__u::string_view)>(
            ::absl::nontype<kInvoker>,
            static_cast<const unsigned char*>(state));
      }).Decode(__f_decoder));
}

static_assert(
    (int (*)(
        class absl::FunctionRef<int(class std::basic_string_view<
                                    char, struct std::char_traits<char>>)>)) &
    ::WithAbslStringViewFunctionRef);

extern "C" int
__rust_thunk___Z30WithAbslStringViewAnyInvocableN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE(
    const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::AnyInvocableAbi<int(::std::__u::string_view) const>::kSize, f);
  return WithAbslStringViewAnyInvocable(
      ::crubit::AnyInvocableAbi<int(::std::__u::string_view) const>(
          [](::absl::internal_any_invocable::FunctionToCall operation,
             ::absl::internal_any_invocable::TypeErasedState* from,
             ::absl::internal_any_invocable::TypeErasedState* to) noexcept {
            __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                operation, from, to);
          },
          [](::absl::internal_any_invocable::TypeErasedState* state,
             ::absl::internal_any_invocable::ForwardedParameterType<
                 ::std::__u::string_view>
                 param_0) noexcept -> int {
            ::crubit::Slot<::std::__u::string_view> stack_param_0(
                std::move(param_0));
            return __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                state, stack_param_0.Get());
          })
          .Decode(__f_decoder));
}

static_assert((int (*)(class absl::AnyInvocable<
                       int(class std::basic_string_view<
                           char, struct std::char_traits<char>>) const>)) &
              ::WithAbslStringViewAnyInvocable);

extern "C" int
__rust_thunk___Z29WithStdStringViewAnyInvocableN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE(
    const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::AnyInvocableAbi<int(::std::__u::string_view) const>::kSize, f);
  return WithStdStringViewAnyInvocable(
      ::crubit::AnyInvocableAbi<int(::std::__u::string_view) const>(
          [](::absl::internal_any_invocable::FunctionToCall operation,
             ::absl::internal_any_invocable::TypeErasedState* from,
             ::absl::internal_any_invocable::TypeErasedState* to) noexcept {
            __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                operation, from, to);
          },
          [](::absl::internal_any_invocable::TypeErasedState* state,
             ::absl::internal_any_invocable::ForwardedParameterType<
                 ::std::__u::string_view>
                 param_0) noexcept -> int {
            ::crubit::Slot<::std::__u::string_view> stack_param_0(
                std::move(param_0));
            return __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                state, stack_param_0.Get());
          })
          .Decode(__f_decoder));
}

static_assert((int (*)(class absl::AnyInvocable<
                       int(class std::basic_string_view<
                           char, struct std::char_traits<char>>) const>)) &
              ::WithStdStringViewAnyInvocable);

extern "C" int
__rust_thunk___Z19WithSpanFunctionRefN4absl11FunctionRefIFiNS_4SpanIKiEEEEE(
    const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::CallableRefAbi<
          ::absl::FunctionRef<int(class absl::Span<const int>)>>::kSize,
      f);
  return WithSpanFunctionRef(
      ::crubit::CallableRefAbi<::absl::FunctionRef<int(
          class absl::Span<const int>)>>([](const void* state)
                                             -> ::absl::FunctionRef<int(
                                                 class absl::Span<const int>)> {
        static constexpr auto kInvoker =
            +[](const unsigned char* state,
                class absl::Span<const int> param_0) noexcept -> int {
          ::crubit::Slot<class absl::Span<const int>> stack_param_0(
              std::move(param_0));
          return __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiNS_4SpanIKiEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
              state, stack_param_0.Get());
        };
        return ::absl::FunctionRef<int(class absl::Span<const int>)>(
            ::absl::nontype<kInvoker>,
            static_cast<const unsigned char*>(state));
      }).Decode(__f_decoder));
}

static_assert(
    (int (*)(class absl::FunctionRef<int(class absl::Span<const int>)>)) &
    ::WithSpanFunctionRef);

extern "C" int
__rust_thunk___Z19WithViewFunctionRefiN4absl11FunctionRefIFi12ParamIntViewEEE(
    int value, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::CallableRefAbi<
          ::absl::FunctionRef<int(class ParamIntView)>>::kSize,
      f);
  return WithViewFunctionRef(
      value,
      ::crubit::CallableRefAbi<::absl::FunctionRef<int(
          class ParamIntView)>>([](const void* state)
                                    -> ::absl::FunctionRef<int(
                                        class ParamIntView)> {
        static constexpr auto kInvoker =
            +[](const unsigned char* state,
                class ParamIntView param_0) noexcept -> int {
          ::crubit::Slot<class ParamIntView> stack_param_0(std::move(param_0));
          return __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
              state, stack_param_0.Get());
        };
        return ::absl::FunctionRef<int(class ParamIntView)>(
            ::absl::nontype<kInvoker>,
            static_cast<const unsigned char*>(state));
      }).Decode(__f_decoder));
}

static_assert((int (*)(int, class absl::FunctionRef<int(class ParamIntView)>)) &
              ::WithViewFunctionRef);

extern "C" int
__rust_thunk___Z20WithViewAnyInvocableiN4absl12AnyInvocableIKFi12ParamIntViewEEE(
    int value, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::AnyInvocableAbi<int(class ParamIntView) const>::kSize, f);
  return WithViewAnyInvocable(
      value,
      ::crubit::AnyInvocableAbi<int(class ParamIntView) const>(
          [](::absl::internal_any_invocable::FunctionToCall operation,
             ::absl::internal_any_invocable::TypeErasedState* from,
             ::absl::internal_any_invocable::TypeErasedState* to) noexcept {
            __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                operation, from, to);
          },
          [](::absl::internal_any_invocable::TypeErasedState* state,
             ::absl::internal_any_invocable::ForwardedParameterType<
                 class ParamIntView>
                 param_0) noexcept -> int {
            ::crubit::Slot<class ParamIntView> stack_param_0(
                std::move(param_0));
            return __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                state, stack_param_0.Get());
          })
          .Decode(__f_decoder));
}

static_assert(
    (int (*)(int, class absl::AnyInvocable<int(class ParamIntView) const>)) &
    ::WithViewAnyInvocable);

extern "C" int
__rust_thunk___Z27WithConstViewRefFunctionRefiN4absl11FunctionRefIFiRK12ParamIntViewEEE(
    int value, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::CallableRefAbi<
          ::absl::FunctionRef<int(class ParamIntView const&)>>::kSize,
      f);
  return WithConstViewRefFunctionRef(
      value,
      ::crubit::CallableRefAbi<::absl::FunctionRef<int(
          class ParamIntView const&)>>([](const void* state)
                                           -> ::absl::FunctionRef<int(
                                               class ParamIntView const&)> {
        static constexpr auto kInvoker =
            +[](const unsigned char* state,
                class ParamIntView const& param_0) noexcept -> int {
          return __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiRK12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
              state, param_0);
        };
        return ::absl::FunctionRef<int(class ParamIntView const&)>(
            ::absl::nontype<kInvoker>,
            static_cast<const unsigned char*>(state));
      }).Decode(__f_decoder));
}

static_assert(
    (int (*)(int, class absl::FunctionRef<int(const class ParamIntView&)>)) &
    ::WithConstViewRefFunctionRef);

extern "C" int
__rust_thunk___Z28WithOptionalViewAnyInvocableiN4absl12AnyInvocableIKFiNSt3__u8optionalI12ParamIntViewEEEEE(
    int value, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::AnyInvocableAbi<int(class std::optional<class ParamIntView>)
                                    const>::kSize,
      f);
  return WithOptionalViewAnyInvocable(
      value,
      ::crubit::AnyInvocableAbi<int(class std::optional<class ParamIntView>)
                                    const>(
          [](::absl::internal_any_invocable::FunctionToCall operation,
             ::absl::internal_any_invocable::TypeErasedState* from,
             ::absl::internal_any_invocable::TypeErasedState* to) noexcept {
            __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u8optionalI12ParamIntViewEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                operation, from, to);
          },
          [](::absl::internal_any_invocable::TypeErasedState* state,
             ::absl::internal_any_invocable::ForwardedParameterType<
                 class std::optional<class ParamIntView>>
                 param_0) noexcept -> int {
            ::crubit::Slot<class std::optional<class ParamIntView>>
                stack_param_0(std::move(param_0));
            return __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u8optionalI12ParamIntViewEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
                state, stack_param_0.Get());
          })
          .Decode(__f_decoder));
}

static_assert((int (*)(int,
                       class absl::AnyInvocable<int(
                           class std::optional<class ParamIntView>) const>)) &
              ::WithOptionalViewAnyInvocable);

extern "C" void
__rust_thunk___Z28WithIncompleteRefFunctionRefN4absl11FunctionRefIFvRK16IncompleteTargetEEE(
    const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::CallableRefAbi<
          ::absl::FunctionRef<void(IncompleteTarget const&)>>::kSize,
      f);
  WithIncompleteRefFunctionRef(
      ::crubit::CallableRefAbi<::absl::FunctionRef<void(
          IncompleteTarget const&)>>([](const void* state)
                                         -> ::absl::FunctionRef<void(
                                             IncompleteTarget const&)> {
        static constexpr auto kInvoker =
            +[](const unsigned char* state,
                IncompleteTarget const& param_0) noexcept -> void {
          __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFvRK16IncompleteTargetEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
              state, param_0);
        };
        return ::absl::FunctionRef<void(IncompleteTarget const&)>(
            ::absl::nontype<kInvoker>,
            static_cast<const unsigned char*>(state));
      }).Decode(__f_decoder));
}

static_assert(
    (void (*)(class absl::FunctionRef<void(const struct IncompleteTarget&)>)) &
    ::WithIncompleteRefFunctionRef);

extern "C" int
__rust_thunk___Z31WithThreadSafeMutRefFunctionRefiN4absl11FunctionRefIFiR15ThreadSafeStoreEEE(
    int initial, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::CallableRefAbi<
          ::absl::FunctionRef<int(class ThreadSafeStore&)>>::kSize,
      f);
  return WithThreadSafeMutRefFunctionRef(
      initial,
      ::crubit::CallableRefAbi<::absl::FunctionRef<int(
          class ThreadSafeStore&)>>([](const void* state)
                                        -> ::absl::FunctionRef<int(
                                            class ThreadSafeStore&)> {
        static constexpr auto kInvoker =
            +[](const unsigned char* state,
                class ThreadSafeStore& param_0) noexcept -> int {
          return __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiR15ThreadSafeStoreEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
              state, param_0);
        };
        return ::absl::FunctionRef<int(class ThreadSafeStore&)>(
            ::absl::nontype<kInvoker>,
            static_cast<const unsigned char*>(state));
      }).Decode(__f_decoder));
}

static_assert((int (*)(int,
                       class absl::FunctionRef<int(class ThreadSafeStore&)>)) &
              ::WithThreadSafeMutRefFunctionRef);

extern "C" int
__rust_thunk___Z33WithThreadSafeConstRefFunctionRefiN4absl11FunctionRefIFiRK15ThreadSafeStoreEEE(
    int initial, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::CallableRefAbi<
          ::absl::FunctionRef<int(class ThreadSafeStore const&)>>::kSize,
      f);
  return WithThreadSafeConstRefFunctionRef(
      initial,
      ::crubit::CallableRefAbi<::absl::FunctionRef<int(
          class ThreadSafeStore const&)>>([](const void* state)
                                              -> ::absl::FunctionRef<int(
                                                  class
                                                  ThreadSafeStore const&)> {
        static constexpr auto kInvoker =
            +[](const unsigned char* state,
                class ThreadSafeStore const& param_0) noexcept -> int {
          return __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFiRK15ThreadSafeStoreEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
              state, param_0);
        };
        return ::absl::FunctionRef<int(class ThreadSafeStore const&)>(
            ::absl::nontype<kInvoker>,
            static_cast<const unsigned char*>(state));
      }).Decode(__f_decoder));
}

static_assert(
    (int (*)(int, class absl::FunctionRef<int(const class ThreadSafeStore&)>)) &
    ::WithThreadSafeConstRefFunctionRef);

extern "C" void __rust_thunk___Z15MakeUnpinReaderv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::AnyInvocableAbi<int(struct UnpinBox const&) const>::kSize,
      __return_abi_buffer);
  ::crubit::AnyInvocableAbi<int(struct UnpinBox const&) const>(
      [](::absl::internal_any_invocable::FunctionToCall operation,
         ::absl::internal_any_invocable::TypeErasedState* from,
         ::absl::internal_any_invocable::TypeErasedState* to) noexcept {
        __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
            operation, from, to);
      },
      [](::absl::internal_any_invocable::TypeErasedState* state,
         ::absl::internal_any_invocable::ForwardedParameterType<
             struct UnpinBox const&>
             param_0) noexcept -> int {
        return __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiRK8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
            state, param_0);
      })
      .Encode(MakeUnpinReader(), __return_encoder);
}

static_assert(
    (class absl::AnyInvocable<int(const struct UnpinBox&) const> (*)()) &
    ::MakeUnpinReader);

extern "C" void __rust_thunk___Z26MakeStringViewLengthReaderv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::AnyInvocableAbi<int(::std::__u::string_view) const>::kSize,
      __return_abi_buffer);
  ::crubit::AnyInvocableAbi<int(::std::__u::string_view) const>(
      [](::absl::internal_any_invocable::FunctionToCall operation,
         ::absl::internal_any_invocable::TypeErasedState* from,
         ::absl::internal_any_invocable::TypeErasedState* to) noexcept {
        __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
            operation, from, to);
      },
      [](::absl::internal_any_invocable::TypeErasedState* state,
         ::absl::internal_any_invocable::ForwardedParameterType<
             ::std::__u::string_view>
             param_0) noexcept -> int {
        ::crubit::Slot<::std::__u::string_view> stack_param_0(
            std::move(param_0));
        return __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFiNSt3__u17basic_string_viewIcNS1_11char_traitsIcEEEEEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
            state, stack_param_0.Get());
      })
      .Encode(MakeStringViewLengthReader(), __return_encoder);
}

static_assert(
    (class absl::AnyInvocable<
        int(class std::basic_string_view<char, struct std::char_traits<char>>)
            const> (*)()) &
    ::MakeStringViewLengthReader);

extern "C" void __rust_thunk___Z22MakeParamIntViewReaderv(
    unsigned char* __return_abi_buffer) {
  ::crubit::Encoder __return_encoder(
      ::crubit::AnyInvocableAbi<int(class ParamIntView) const>::kSize,
      __return_abi_buffer);
  ::crubit::AnyInvocableAbi<int(class ParamIntView) const>(
      [](::absl::internal_any_invocable::FunctionToCall operation,
         ::absl::internal_any_invocable::TypeErasedState* from,
         ::absl::internal_any_invocable::TypeErasedState* to) noexcept {
        __crubit_manager___CcTemplateInstN4absl12AnyInvocableIKFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
            operation, from, to);
      },
      [](::absl::internal_any_invocable::TypeErasedState* state,
         ::absl::internal_any_invocable::ForwardedParameterType<
             class ParamIntView>
             param_0) noexcept -> int {
        ::crubit::Slot<class ParamIntView> stack_param_0(std::move(param_0));
        return __crubit_invoker___CcTemplateInstN4absl12AnyInvocableIKFi12ParamIntViewEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
            state, stack_param_0.Get());
      })
      .Encode(MakeParamIntViewReader(), __return_encoder);
}

static_assert((class absl::AnyInvocable<int(class ParamIntView) const> (*)()) &
              ::MakeParamIntViewReader);

static_assert(CRUBIT_SIZEOF(struct CallbackConfigured) == 4);
static_assert(alignof(struct CallbackConfigured) == 4);
static_assert(CRUBIT_OFFSET_OF(value, struct CallbackConfigured) == 0);

extern "C" void
__rust_thunk___ZN18CallbackConfiguredC1EN4absl11FunctionRefIFvR8UnpinBoxEEE(
    struct CallbackConfigured* __this, const unsigned char* f) {
  ::crubit::Decoder __f_decoder(
      ::crubit::CallableRefAbi<
          ::absl::FunctionRef<void(struct UnpinBox&)>>::kSize,
      f);
  crubit::construct_at(
      __this,
      ::crubit::CallableRefAbi<::absl::FunctionRef<void(
          struct UnpinBox&)>>([](const void* state)
                                  -> ::absl::FunctionRef<void(
                                      struct UnpinBox&)> {
        static constexpr auto kInvoker =
            +[](const unsigned char* state,
                struct UnpinBox& param_0) noexcept -> void {
          __crubit_invoker___CcTemplateInstN4absl11FunctionRefIFvR8UnpinBoxEEE__2f_2fthird_5fparty_2fcrubit_2frs_5fbindings_5ffrom_5fcc_2ftest_2fassume_5flifetimes_3acallable_5fparam(
              state, param_0);
        };
        return ::absl::FunctionRef<void(struct UnpinBox&)>(
            ::absl::nontype<kInvoker>,
            static_cast<const unsigned char*>(state));
      }).Decode(__f_decoder));
}

static_assert(CRUBIT_SIZEOF(class std::reverse_iterator<const char*>) == 8);
static_assert(alignof(class std::reverse_iterator<const char*>) == 8);

extern "C" void __rust_thunk__16bfd54f__ZNSt3__u16reverse_iteratorIPKcEC1Ev(
    class std::reverse_iterator<const char*>* __this) {
  crubit::construct_at(__this);
}

extern "C" void __rust_thunk__3b456029__ZNSt3__u16reverse_iteratorIPKcEC1ES2_(
    class std::reverse_iterator<const char*>* __this, char const* __x) {
  crubit::construct_at(__this, __x);
}

extern "C" char const*
__rust_thunk__d9a3250e__ZNKSt3__u16reverse_iteratorIPKcE4baseEv(
    class std::reverse_iterator<const char*> const* __this) {
  return __this->base();
}

static_assert((char const* (::std::reverse_iterator<const char*>::*)() const) &
              ::std::reverse_iterator<const char*>::base);

#pragma clang diagnostic pop
