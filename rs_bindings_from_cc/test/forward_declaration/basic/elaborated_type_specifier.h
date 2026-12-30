// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

#ifndef THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_FORWARD_DECLARATION_BASIC_ELABORATED_TYPE_SPECIFIER_H_
#define THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_FORWARD_DECLARATION_BASIC_ELABORATED_TYPE_SPECIFIER_H_

namespace elaborated {

class Holder {
 public:
  typedef const struct Fwd* FwdPtr;
  typedef const struct LaterDefined* DefinedPtr;
  class Nested {
   public:
    typedef const struct NestedSiblingFwd* SiblingPtr;
  };
};

struct LaterDefined {
  int x;
};

inline void TakeParamFwd(struct ParamFwd*) {}

}  // namespace elaborated

class GlobalHolder {
 public:
  typedef const struct GlobalFwd* FwdPtr;
};

#endif  // THIRD_PARTY_CRUBIT_RS_BINDINGS_FROM_CC_TEST_FORWARD_DECLARATION_BASIC_ELABORATED_TYPE_SPECIFIER_H_
