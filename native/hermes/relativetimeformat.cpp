#include <formatjs/hermes/bridge.h>
#include <formatjs/hermes/intl_relativetimeformat.h>
#include <formatjs/intl/relativetimeformat.h>

#include <cstdint>
#include <cstring>
#include <memory>
#include <string>
#include <utility>
#include <vector>

namespace formatjs {
namespace jsi = facebook::jsi;
namespace {
constexpr char wrapperSource[] =
#include "relativetimeformat.inc"
    ;
using Registry = std::unique_ptr<FormatjsRelativeRegistry, decltype(&formatjs_relative_registry_destroy)>;
using RelativeRecord = hermes_bridge::Record<FormatjsRelativeHandle, formatjs_relative_destroy>;
using RelativeSnapshot = hermes_bridge::Record<FormatjsRelativeResolution, formatjs_relative_snapshot_destroy>;
using Bytes = hermes_bridge::Buffer<FormatjsRelativeBytes, formatjs_relative_bytes_free>;
using hermes_bridge::bytesOf;
jsi::Value result(jsi::Runtime &rt, int32_t status, const Bytes &bytes) {
  return hermes_bridge::result(rt, status, bytes, 2, "Rust RelativeTimeFormat bridge failed");
}

std::shared_ptr<RelativeRecord> record(jsi::Runtime &rt, const jsi::Value &value) {
  return hermes_bridge::record<RelativeRecord>(rt, value, "Expected RelativeTimeFormat record", "Invalid RelativeTimeFormat record");
}

uint32_t readU32Le(const uint8_t *p) {
  return static_cast<uint32_t>(p[0])
      | (static_cast<uint32_t>(p[1]) << 8)
      | (static_cast<uint32_t>(p[2]) << 16)
      | (static_cast<uint32_t>(p[3]) << 24);
}

jsi::Value decodePackedParts(jsi::Runtime &rt, const jsi::Function &buildParts, const uint8_t *data, size_t len) {
  if (len < 4) throw jsi::JSError(rt, "Malformed RelativeTimeFormat packed parts");
  const uint32_t count = readU32Le(data);
  size_t pos = 4;
  if (count == 0) {
    return buildParts.call(rt, jsi::Value::undefined(), 0);
  }
  constexpr uint32_t kChunk = 32;
  jsi::Value out = jsi::Value::undefined();
  uint32_t produced = 0;
  std::vector<jsi::Value> callArgs;
  while (produced < count) {
    const uint32_t batch = (count - produced > kChunk) ? kChunk : (count - produced);
    callArgs.clear();
    callArgs.reserve(2 + static_cast<size_t>(batch) * 3);
    callArgs.emplace_back(rt, out);
    callArgs.emplace_back(static_cast<double>(produced));
    for (uint32_t i = 0; i < batch; ++i) {
      if (pos + 6 > len) throw jsi::JSError(rt, "Malformed RelativeTimeFormat packed part header");
      const uint8_t typeLen = data[pos];
      const uint8_t unitLen = data[pos + 1];
      const uint32_t valLen = readU32Le(data + pos + 2);
      pos += 6;
      const size_t payload = static_cast<size_t>(typeLen) + static_cast<size_t>(unitLen) + static_cast<size_t>(valLen);
      if (pos + payload > len) throw jsi::JSError(rt, "Malformed RelativeTimeFormat packed part payload");
      const uint8_t *typePtr = data + pos;
      const uint8_t *unitPtr = typePtr + typeLen;
      const uint8_t *valPtr = unitPtr + unitLen;
      pos += payload;
      callArgs.emplace_back(jsi::String::createFromUtf8(rt, typePtr, typeLen));
      callArgs.emplace_back(jsi::String::createFromUtf8(rt, valPtr, valLen));
      if (unitLen > 0) {
        callArgs.emplace_back(jsi::String::createFromUtf8(rt, unitPtr, unitLen));
      } else {
        callArgs.emplace_back(jsi::Value::undefined());
      }
    }
    out = buildParts.call(rt, const_cast<const jsi::Value *>(callArgs.data()), callArgs.size());
    produced += batch;
  }
  return out;
}

template <typename Fn>
int32_t withLocaleSlices(jsi::Runtime &rt, const jsi::Value &arg, Fn &&fn) {
  if (arg.isUndefined()) {
    return fn(nullptr, 0);
  }
  if (arg.isString()) {
    auto tag = arg.asString(rt).utf8(rt);
    FormatjsRelativeLocaleSlice slice{bytesOf(tag), tag.size()};
    return fn(&slice, 1);
  }
  auto list = arg.asObject(rt).asArray(rt);
  const size_t length = list.size(rt);
  if (length == 0) {
    return fn(nullptr, 0);
  }
  if (length == 1) {
    auto item = list.getValueAtIndex(rt, 0);
    if (!item.isString()) throw jsi::JSError(rt, "Expected RelativeTimeFormat locale string");
    auto tag = item.asString(rt).utf8(rt);
    FormatjsRelativeLocaleSlice slice{bytesOf(tag), tag.size()};
    return fn(&slice, 1);
  }
  std::vector<std::string> owned;
  std::vector<FormatjsRelativeLocaleSlice> slices;
  owned.reserve(length);
  slices.reserve(length);
  for (size_t i = 0; i < length; ++i) {
    auto item = list.getValueAtIndex(rt, i);
    if (!item.isString()) throw jsi::JSError(rt, "Expected RelativeTimeFormat locale string");
    owned.push_back(item.asString(rt).utf8(rt));
  }
  for (const auto &tag : owned) slices.push_back(FormatjsRelativeLocaleSlice{bytesOf(tag), tag.size()});
  return fn(slices.data(), slices.size());
}
} // namespace

void installRelativeTimeFormat(jsi::Runtime &runtime, jsi::Object &extensions) {
  FormatjsRelativeRegistry *raw = nullptr;
  if (formatjs_relative_registry_create(&raw) != 0) throw jsi::JSError(runtime, "Cannot create relative-time locale registry");
  auto registry = std::make_shared<Registry>(raw, formatjs_relative_registry_destroy);
  jsi::Object bridge(runtime);
  bridge.setProperty(runtime, "nativeLoad", hermes_bridge::load(runtime, "relativeLoad", "Expected relative-time locale JSON", "Rust relative-time locale load failed", formatjs_relative_registry_load, registry));
  bridge.setProperty(runtime, "nativeInfo", hermes_bridge::json<0, Bytes>(runtime, "relativeInfo", nullptr, {2, "Rust RelativeTimeFormat bridge failed"}, formatjs_relative_registry_info, registry));
  hermes_bridge::bind(runtime, bridge, "nativeSupported", "relativeSupported", 2,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isBool())
          throw jsi::JSError(rt, "Expected RelativeTimeFormat requested locales and lookup flag");
        uint8_t stackFlags[8];
        std::vector<uint8_t> heapFlags;
        size_t length = 0;
        const bool lookup = args[1].getBool();
        auto code = withLocaleSlices(rt, args[0], [&](const FormatjsRelativeLocaleSlice *slices, size_t len) {
          length = len;
          uint8_t *flags = stackFlags;
          if (len > sizeof(stackFlags)) {
            heapFlags.resize(len);
            flags = heapFlags.data();
          }
          return formatjs_relative_supported_typed(registry->get(), slices, len, lookup, flags);
        });
        if (code != 0) return jsi::Value(-hermes_bridge::status(rt, code, 2, "Rust RelativeTimeFormat bridge failed").asNumber());
        const uint8_t *flags = length <= sizeof(stackFlags) ? stackFlags : heapFlags.data();
        if (length <= 30) {
          uint32_t mask = 0;
          for (size_t i = 0; i < length; ++i) {
            if (flags[i]) mask |= (1u << i);
          }
          return jsi::Value(static_cast<double>(mask));
        }
        std::string bits(length, '0');
        for (size_t i = 0; i < length; ++i) {
          if (flags[i]) bits[i] = '1';
        }
        return jsi::String::createFromAscii(rt, bits);
      });
  hermes_bridge::bind(runtime, bridge, "nativeCreateDefault", "relativeCreateDefault", 1,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 1 || (!args[0].isUndefined() && !args[0].isString() && !args[0].isObject()))
          throw jsi::JSError(rt, "Expected RelativeTimeFormat requested locales");
        FormatjsRelativeHandle *handle = nullptr;
        auto code = withLocaleSlices(rt, args[0], [&](const FormatjsRelativeLocaleSlice *slices, size_t len) {
          return formatjs_relative_create_default_typed(registry->get(), slices, len, &handle);
        });
        return hermes_bridge::created<RelativeRecord>(rt, code, handle, 2, "Rust RelativeTimeFormat construction failed");
      });
  hermes_bridge::bind(runtime, bridge, "nativeCreateFull", "relativeCreateFull", 5,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 5
            || (!args[0].isUndefined() && !args[0].isString() && !args[0].isObject())
            || !args[1].isBool()
            || (!args[2].isUndefined() && !args[2].isString())
            || !args[3].isNumber()
            || !args[4].isNumber())
          throw jsi::JSError(rt, "Expected RelativeTimeFormat locales, lookup, numberingSystem, style and numeric");
        const bool lookup = args[1].getBool();
        std::string nu;
        const uint8_t *nuPtr = nullptr;
        size_t nuLen = 0;
        if (args[2].isString()) {
          nu = args[2].asString(rt).utf8(rt);
          nuPtr = bytesOf(nu);
          nuLen = nu.size();
        }
        FormatjsRelativeResolution *res = nullptr;
        auto code = withLocaleSlices(rt, args[0], [&](const FormatjsRelativeLocaleSlice *slices, size_t len) {
          return formatjs_relative_resolve_snapshot_typed(registry->get(), slices, len, lookup, nuPtr, nuLen, &res);
        });
        if (code != 0) {
          if (res != nullptr) formatjs_relative_snapshot_destroy(res);
          return hermes_bridge::status(rt, code, 2, "Rust RelativeTimeFormat resolution failed");
        }
        FormatjsRelativeHandle *handle = nullptr;
        code = formatjs_relative_create_from_snapshot_typed(
            res, static_cast<uint8_t>(args[3].asNumber()), static_cast<uint8_t>(args[4].asNumber()), &handle);
        formatjs_relative_snapshot_destroy(res);
        return hermes_bridge::created<RelativeRecord>(rt, code, handle, 2, "Rust RelativeTimeFormat construction failed");
      });
  hermes_bridge::bind(runtime, bridge, "nativeResolve", "relativeResolve", 3,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 3 || !args[0].isObject() || !args[1].isBool() || (!args[2].isUndefined() && !args[2].isString()))
          throw jsi::JSError(rt, "Expected RelativeTimeFormat locales, lookup flag and optional numberingSystem");
        const bool lookup = args[1].getBool();
        std::string nu;
        const uint8_t *nuPtr = nullptr;
        size_t nuLen = 0;
        if (args[2].isString()) {
          nu = args[2].asString(rt).utf8(rt);
          nuPtr = bytesOf(nu);
          nuLen = nu.size();
        }
        FormatjsRelativeResolution *handle = nullptr;
        auto code = withLocaleSlices(rt, args[0], [&](const FormatjsRelativeLocaleSlice *slices, size_t len) {
          return formatjs_relative_resolve_snapshot_typed(registry->get(), slices, len, lookup, nuPtr, nuLen, &handle);
        });
        return hermes_bridge::created<RelativeSnapshot>(rt, code, handle, 2, "Rust RelativeTimeFormat resolution failed");
      });
  hermes_bridge::bind(runtime, bridge, "nativeCreate", "relativeCreate", 3,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 3 || !args[0].isObject() || !args[1].isNumber() || !args[2].isNumber())
          throw jsi::JSError(rt, "Expected relative-time resolution, style and numeric");
        auto snapshot = hermes_bridge::record<RelativeSnapshot>(rt, args[0], "Expected RelativeTimeFormat resolution", "Invalid RelativeTimeFormat resolution");
        FormatjsRelativeHandle *handle = nullptr;
        auto code = formatjs_relative_create_from_snapshot_typed(
            snapshot->handle.get(), static_cast<uint8_t>(args[1].asNumber()), static_cast<uint8_t>(args[2].asNumber()), &handle);
        return hermes_bridge::created<RelativeRecord>(rt, code, handle, 2, "Rust RelativeTimeFormat construction failed");
      });
  hermes_bridge::bind(runtime, bridge, "nativeQuery", "relativeQuery", 2, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2 || !args[1].isString()) throw jsi::JSError(rt, "Expected relative-time record and query JSON");
    auto model = record(rt, args[0]);
    auto data = args[1].asString(rt).utf8(rt);
    Bytes bytes;
    return result(rt, formatjs_relative_query(model->handle.get(), bytesOf(data), data.size(), &bytes.value), bytes);
  });
  hermes_bridge::bind(runtime, bridge, "nativeFormat", "relativeFormat", 3,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 3 || !args[0].isObject() || !args[1].isNumber() || !args[2].isString())
          throw jsi::JSError(rt, "Expected RelativeTimeFormat record, value and unit");
        auto model = record(rt, args[0]);
        auto value = args[1].asNumber();
        auto unit = args[2].asString(rt).utf16(rt);
        Bytes bytes;
        auto code = formatjs_relative_format_number(model->handle.get(), value,
            reinterpret_cast<const uint16_t *>(unit.data()), unit.size(), &bytes.value);
        return result(rt, code, bytes);
      });
  hermes_bridge::bind(runtime, bridge, "nativeParts", "relativeParts", 4,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 4 || !args[0].isObject() || !args[1].isNumber() || !args[2].isString() || !args[3].isObject())
          throw jsi::JSError(rt, "Expected RelativeTimeFormat record, value, unit and builder");
        auto model = record(rt, args[0]);
        auto value = args[1].asNumber();
        auto unit = args[2].asString(rt).utf16(rt);
        auto buildParts = args[3].asObject(rt).asFunction(rt);
        Bytes bytes;
        auto code = formatjs_relative_format_to_parts_number_packed(model->handle.get(), value,
            reinterpret_cast<const uint16_t *>(unit.data()), unit.size(), &bytes.value);
        if (code != 0) return hermes_bridge::status(rt, code, 2, "Rust RelativeTimeFormat bridge failed");
        return decodePackedParts(rt, buildParts, bytes.value.data, bytes.value.len);
      });
  hermes_bridge::bind(runtime, bridge, "nativeResolvedOptions", "relativeResolvedOptions", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isObject())
          throw jsi::JSError(rt, "Expected RelativeTimeFormat record and builder");
        auto model = record(rt, args[0]);
        auto build = args[1].asObject(rt).asFunction(rt);
        FormatjsRelativeResolvedOptions resolved{};
        auto code = formatjs_relative_resolved_options(model->handle.get(), &resolved);
        if (code != 0) throw jsi::JSError(rt, "Rust RelativeTimeFormat bridge failed");
        return build.call(
            rt,
            jsi::String::createFromUtf8(rt, resolved.locale_ptr, resolved.locale_len),
            jsi::Value(static_cast<double>(resolved.style)),
            jsi::Value(static_cast<double>(resolved.numeric)),
            jsi::String::createFromUtf8(rt, resolved.numbering_system_ptr, resolved.numbering_system_len));
      });
  extensions.getPropertyAsFunction(runtime, "IntlRelativeTimeFormat").call(runtime, bridge);
}
void installRelativeTimeFormat(jsi::Runtime &runtime) {
  auto extensions = hermes_bridge::factory(runtime, wrapperSource, "formatjs:RelativeTimeFormat", "IntlRelativeTimeFormat");
  installRelativeTimeFormat(runtime, extensions);
}
} // namespace formatjs
