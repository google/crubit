# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

# Builds configuration CONFIG of the multi-config build in BINARY_DIR and runs
# its `main` test.
execute_process(
  COMMAND ${CMAKE_COMMAND} --build ${BINARY_DIR} --config ${CONFIG}
  COMMAND_ERROR_IS_FATAL ANY)
execute_process(
  COMMAND ${CMAKE_CTEST_COMMAND} --test-dir ${BINARY_DIR} -C ${CONFIG}
          -R "^main$" --output-on-failure --no-tests=error
  COMMAND_ERROR_IS_FATAL ANY)
