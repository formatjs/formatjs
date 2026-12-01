#include "NativeFormatjsHermesTemporal.h"

#include <formatjs/hermes/temporal.h>

#include <cstdlib>
#include <string>

#if defined(__APPLE__)
#include <CoreFoundation/CoreFoundation.h>
#elif defined(__ANDROID__)
#include <sys/system_properties.h>
#endif

namespace facebook::react {
namespace {

std::string systemTimeZoneId() {
#if defined(__APPLE__)
  CFTimeZoneResetSystem();
  CFTimeZoneRef zone = CFTimeZoneCopySystem();
  if (zone != nullptr) {
    CFStringRef name = CFTimeZoneGetName(zone);
    std::string result;
    if (name != nullptr) {
      char buffer[256];
      if (CFStringGetCString(
              name, buffer, sizeof(buffer), kCFStringEncodingUTF8)) {
        result = buffer;
      }
    }
    CFRelease(zone);
    if (!result.empty()) {
      return result;
    }
  }
#elif defined(__ANDROID__)
  char buffer[PROP_VALUE_MAX] = {};
  int len = __system_property_get("persist.sys.timezone", buffer);
  if (len > 0) {
    return std::string(buffer, static_cast<size_t>(len));
  }
#endif
  if (const char* tz = std::getenv("TZ"); tz != nullptr && tz[0] != '\0') {
    if (tz[0] == ':') {
      ++tz;
    }
    if (tz[0] != '\0') {
      return std::string(tz);
    }
  }
  return "UTC";
}

}  // namespace

NativeFormatjsHermesTemporal::NativeFormatjsHermesTemporal(
    std::shared_ptr<CallInvoker> jsInvoker)
    : NativeFormatjsHermesTemporalCxxSpec(std::move(jsInvoker)) {}

bool NativeFormatjsHermesTemporal::install(jsi::Runtime& runtime) {
  formatjs::installTemporal(runtime, {systemTimeZoneId, {}});
  return true;
}

}  // namespace facebook::react
