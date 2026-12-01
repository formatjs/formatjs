#pragma once

#include <FormatjsHermesTemporalSpecJSI.h>

#include <memory>
#include <string>

namespace facebook::react {

class NativeFormatjsHermesTemporal
    : public NativeFormatjsHermesTemporalCxxSpec<NativeFormatjsHermesTemporal> {
 public:
  explicit NativeFormatjsHermesTemporal(std::shared_ptr<CallInvoker> jsInvoker);

  static constexpr auto kModuleName = "NativeFormatjsHermesTemporal";

  bool install(jsi::Runtime& runtime);
};

}  // namespace facebook::react
