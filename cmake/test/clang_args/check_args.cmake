# Part of the Crubit project, under the Apache License v2.0 with LLVM
# Exceptions. See /LICENSE for license information.
# SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

file(READ "${RSP}" content)
if(content MATCHES "(^|\n)\n")
  message(FATAL_ERROR "empty argument line in ${RSP}:\n${content}")
endif()
file(STRINGS "${RSP}" lines)

function(expect_line line)
  if(NOT "${line}" IN_LIST lines)
    message(FATAL_ERROR "expected line `${line}` in ${RSP}:\n${lines}")
  endif()
endfunction()

expect_line("-DFIXTURE_ALWAYS=1")
expect_line("-DFIXTURE_FROM_DEP")
expect_line("-I${INC}")
expect_line("-nostdinc++")
expect_line("-DFIXTURE_COMMA=a,b")
expect_line("-DFIXTURE_GT=2>1")
foreach(define IN ITEMS FIXTURE_DEBUG FIXTURE_CONFIG_FLAG)
  if(CONFIG STREQUAL "Debug")
    expect_line("-D${define}")
  elseif("-D${define}" IN_LIST lines)
    message(FATAL_ERROR "-D${define} present in ${CONFIG} build")
  endif()
endforeach()

foreach(line IN LISTS lines)
  if(line MATCHES "\\$<")
    message(FATAL_ERROR "unevaluated generator expression: ${line}")
  endif()
  if(line MATCHES "/lib(64)?/clang/[0-9.]+/include\"?$")
    message(FATAL_ERROR "clang resource dir must not be passed: ${line}")
  endif()
endforeach()
