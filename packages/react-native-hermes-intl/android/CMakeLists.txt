# Included by React Native Android autolinking (react-native.config.js).
cmake_minimum_required(VERSION 3.17)
project(formatjs_hermes_intl_rn CXX)

set(FORMATJS_RN_ROOT "${CMAKE_CURRENT_LIST_DIR}/..")

if(NOT DEFINED FORMATJS_HERMES_SDK OR FORMATJS_HERMES_SDK STREQUAL "")
  if(DEFINED ENV{FORMATJS_HERMES_SDK} AND NOT "$ENV{FORMATJS_HERMES_SDK}" STREQUAL "")
    set(FORMATJS_HERMES_SDK "$ENV{FORMATJS_HERMES_SDK}")
  else()
    find_program(FORMATJS_NODE_EXECUTABLE NAMES node REQUIRED)
    execute_process(
      COMMAND "${FORMATJS_NODE_EXECUTABLE}" "${FORMATJS_RN_ROOT}/scripts/ensure-sdk.mjs" android
      RESULT_VARIABLE FORMATJS_SDK_RESULT
      OUTPUT_VARIABLE FORMATJS_HERMES_SDK
      ERROR_VARIABLE FORMATJS_SDK_ERROR
      OUTPUT_STRIP_TRAILING_WHITESPACE
    )
    if(NOT FORMATJS_SDK_RESULT EQUAL 0 OR "${FORMATJS_HERMES_SDK}" STREQUAL "")
      message(FATAL_ERROR "Failed to resolve FormatJS Hermes Android SDK:\n${FORMATJS_SDK_ERROR}")
    endif()
  endif()
endif()

include("${FORMATJS_HERMES_SDK}/cmake/FormatJSIntl.cmake")

add_library(formatjs_hermes_intl_rn STATIC
  "${FORMATJS_RN_ROOT}/cpp/NativeFormatjsHermesIntl.cpp"
)
target_include_directories(formatjs_hermes_intl_rn PUBLIC
  "${FORMATJS_RN_ROOT}/cpp"
)
target_compile_features(formatjs_hermes_intl_rn PRIVATE cxx_std_20)
target_link_libraries(formatjs_hermes_intl_rn
  ReactAndroid::jsi
  react_codegen_FormatjsHermesIntlSpec
)

formatjs_intl(formatjs_hermes_intl_rn)
