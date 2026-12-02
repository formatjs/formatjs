# Included by React Native Android autolinking (react-native.config.js).
cmake_minimum_required(VERSION 3.17)
project(formatjs_hermes_temporal_rn CXX)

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

if(CMAKE_ANDROID_ARCH_ABI STREQUAL "arm64-v8a" OR ANDROID_ABI STREQUAL "arm64-v8a")
  set(FORMATJS_TEMPORAL_TRIPLE aarch64-linux-android)
elseif(CMAKE_ANDROID_ARCH_ABI STREQUAL "armeabi-v7a" OR ANDROID_ABI STREQUAL "armeabi-v7a")
  set(FORMATJS_TEMPORAL_TRIPLE armv7-linux-androideabi)
elseif(CMAKE_ANDROID_ARCH_ABI STREQUAL "x86" OR ANDROID_ABI STREQUAL "x86")
  set(FORMATJS_TEMPORAL_TRIPLE i686-linux-android)
elseif(CMAKE_ANDROID_ARCH_ABI STREQUAL "x86_64" OR ANDROID_ABI STREQUAL "x86_64")
  set(FORMATJS_TEMPORAL_TRIPLE x86_64-linux-android)
else()
  message(FATAL_ERROR "FormatJS Temporal: unsupported Android ABI ${CMAKE_ANDROID_ARCH_ABI}/${ANDROID_ABI}")
endif()

set(FORMATJS_TEMPORAL_ARCHIVE "${FORMATJS_HERMES_SDK}/lib/${FORMATJS_TEMPORAL_TRIPLE}/libformatjs_intl_hermes.a")
if(NOT EXISTS "${FORMATJS_TEMPORAL_ARCHIVE}")
  message(FATAL_ERROR "FormatJS Temporal: missing ${FORMATJS_TEMPORAL_ARCHIVE}; extract the matching SDK archive")
endif()

add_library(formatjs_hermes_temporal_rn STATIC
  "${FORMATJS_RN_ROOT}/cpp/NativeFormatjsHermesTemporal.cpp"
  "${FORMATJS_HERMES_SDK}/src/temporal.cpp"
)
target_include_directories(formatjs_hermes_temporal_rn PUBLIC
  "${FORMATJS_RN_ROOT}/cpp"
)
target_include_directories(formatjs_hermes_temporal_rn PRIVATE
  "${FORMATJS_HERMES_SDK}/include"
)
target_compile_features(formatjs_hermes_temporal_rn PRIVATE cxx_std_20)
target_compile_options(formatjs_hermes_temporal_rn PRIVATE -fexceptions)
target_link_libraries(formatjs_hermes_temporal_rn
  ReactAndroid::jsi
  react_codegen_FormatjsHermesTemporalSpec
  "${FORMATJS_TEMPORAL_ARCHIVE}"
  dl
  m
)
