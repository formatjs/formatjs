#pragma once

#include <FormatjsHermesIntlSpecJSI.h>

#include <memory>
#include <optional>
#include <string>

namespace facebook::react {

class NativeFormatjsHermesIntl
    : public NativeFormatjsHermesIntlCxxSpec<NativeFormatjsHermesIntl> {
 public:
  explicit NativeFormatjsHermesIntl(std::shared_ptr<CallInvoker> jsInvoker);

  static constexpr auto kModuleName = "NativeFormatjsHermesIntl";

  bool install(
      jsi::Runtime& runtime,
      std::optional<jsi::Object> extensions);
};

}  // namespace facebook::react
