#include "NativeFormatjsHermesIntl.h"

#include <formatjs/hermes/intl.h>

namespace facebook::react {

NativeFormatjsHermesIntl::NativeFormatjsHermesIntl(
    std::shared_ptr<CallInvoker> jsInvoker)
    : NativeFormatjsHermesIntlCxxSpec(std::move(jsInvoker)) {}

bool NativeFormatjsHermesIntl::install(jsi::Runtime& runtime) {
  formatjs::installIntl(runtime);
  return true;
}

}  // namespace facebook::react
