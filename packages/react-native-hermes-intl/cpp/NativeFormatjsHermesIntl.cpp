#include "NativeFormatjsHermesIntl.h"

#include <formatjs/hermes/intl.h>

namespace facebook::react {

NativeFormatjsHermesIntl::NativeFormatjsHermesIntl(
    std::shared_ptr<CallInvoker> jsInvoker)
    : NativeFormatjsHermesIntlCxxSpec(std::move(jsInvoker)) {}

bool NativeFormatjsHermesIntl::install(
    jsi::Runtime& runtime,
    std::optional<jsi::Object> extensions) {
  if (extensions.has_value()) {
    formatjs::installIntl(runtime, *extensions);
  } else {
    formatjs::installIntl(runtime);
  }
  return true;
}

}  // namespace facebook::react
