#include <formatjs/hermes/bridge.h>
#include <formatjs/hermes/intl_durationformat.h>
#include <formatjs/intl/durationformat.h>

#include <array>
#include <cmath>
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
#include "durationformat.inc"
    ;
using Handle = std::unique_ptr<FormatjsDurationHandle, decltype(&formatjs_duration_destroy)>;
using Construction = std::unique_ptr<FormatjsDurationConstruction, decltype(&formatjs_duration_construction_destroy)>;
using Registry = std::unique_ptr<FormatjsDurationRegistry, decltype(&formatjs_duration_registry_destroy)>;
using DurationRecord = hermes_bridge::Record<FormatjsDurationHandle, formatjs_duration_destroy>;
using ConstructionRecord = hermes_bridge::Record<FormatjsDurationConstruction, formatjs_duration_construction_destroy>;
using Bytes = hermes_bridge::Buffer<FormatjsDurationBytes, formatjs_duration_bytes_free>;
using hermes_bridge::bytesOf;

constexpr const char *kPartTypes[] = {
    "literal",          "integer",           "group",
    "decimal",          "fraction",          "minusSign",
    "plusSign",         "unit",              "nan",
    "infinity",         "compact",           "exponentSeparator",
    "exponentMinusSign","exponentInteger",   "percentSign",
    "currency",         "approximatelySign",
};
constexpr size_t kPartTypeCount = sizeof(kPartTypes) / sizeof(kPartTypes[0]);

constexpr const char *kPartUnits[] = {
    nullptr,      "year",        "month",      "week",
    "day",        "hour",        "minute",     "second",
    "millisecond","microsecond", "nanosecond",
};
constexpr size_t kPartUnitCount = sizeof(kPartUnits) / sizeof(kPartUnits[0]);

jsi::Value status(jsi::Runtime &rt, int32_t code) {
  if (code == 0 || code == 1 || code == 4 || code == 5) return jsi::Value(code);
  throw jsi::JSError(rt, "Rust DurationFormat bridge failed");
}
jsi::Value result(jsi::Runtime &rt, int32_t code, const Bytes &bytes) {
  if (code != 0) return status(rt, code);
  return jsi::String::createFromUtf8(rt, bytes.value.data, bytes.value.len);
}
template <class Record>
std::shared_ptr<Record> record(jsi::Runtime &rt, const jsi::Value &value) {
  if (!value.isObject()) throw jsi::JSError(rt, "Expected DurationFormat record");
  auto object = value.asObject(rt);
  if (!object.isHostObject<Record>(rt)) throw jsi::JSError(rt, "Invalid DurationFormat record");
  return object.getHostObject<Record>(rt);
}
std::string text(jsi::Runtime &rt, const jsi::Value &value) {
  if (!value.isString()) throw jsi::JSError(rt, "Expected DurationFormat JSON string");
  return value.asString(rt).utf8(rt);
}
uint32_t index(jsi::Runtime &rt, const jsi::Value &value, uint32_t max) {
  if (!value.isNumber()) throw jsi::JSError(rt, "Expected DurationFormat index");
  auto number = value.asNumber();
  if (!std::isfinite(number) || number < 0 || number > max || std::floor(number) != number)
    throw jsi::JSError(rt, "Invalid DurationFormat index");
  return static_cast<uint32_t>(number);
}
uint8_t byteArg(jsi::Runtime &rt, const jsi::Value &value) {
  if (!value.isNumber()) throw jsi::JSError(rt, "Expected DurationFormat numeric argument");
  double raw = value.asNumber();
  if (raw < 0 || raw > 255) throw jsi::JSError(rt, "DurationFormat numeric argument out of range");
  return static_cast<uint8_t>(raw);
}
uint32_t u32Arg(jsi::Runtime &rt, const jsi::Value &value) {
  if (!value.isNumber()) throw jsi::JSError(rt, "Expected DurationFormat bitmask argument");
  double raw = value.asNumber();
  if (!std::isfinite(raw) || raw < 0 || raw > 4294967295.0)
    throw jsi::JSError(rt, "DurationFormat bitmask out of range");
  return static_cast<uint32_t>(raw);
}

struct LocalesBuffer {
  std::array<std::string, 4> inlineStrings;
  std::array<FormatjsDurationSlice, 4> inlineSlices;
  std::vector<std::string> heapStrings;
  std::vector<FormatjsDurationSlice> heapSlices;
  const FormatjsDurationSlice *data = nullptr;
  size_t len = 0;

  void extract(jsi::Runtime &rt, const jsi::Value &arg) {
    if (arg.isUndefined()) {
      data = nullptr;
      len = 0;
      return;
    }
    if (arg.isString()) {
      inlineStrings[0] = arg.asString(rt).utf8(rt);
      inlineSlices[0] = {bytesOf(inlineStrings[0]), inlineStrings[0].size()};
      data = inlineSlices.data();
      len = 1;
      return;
    }
    auto arr = arg.asObject(rt).asArray(rt);
    size_t n = arr.size(rt);
    len = n;
    if (n == 0) {
      data = nullptr;
      return;
    }
    if (n <= 4) {
      for (size_t i = 0; i < n; ++i) {
        inlineStrings[i] = arr.getValueAtIndex(rt, i).asString(rt).utf8(rt);
        inlineSlices[i] = {bytesOf(inlineStrings[i]), inlineStrings[i].size()};
      }
      data = inlineSlices.data();
    } else {
      heapStrings.resize(n);
      heapSlices.resize(n);
      for (size_t i = 0; i < n; ++i) {
        heapStrings[i] = arr.getValueAtIndex(rt, i).asString(rt).utf8(rt);
        heapSlices[i] = {bytesOf(heapStrings[i]), heapStrings[i].size()};
      }
      data = heapSlices.data();
    }
  }
};

uint32_t readU32(const uint8_t *ptr) {
  uint32_t value = 0;
  std::memcpy(&value, ptr, sizeof(value));
  return value;
}

jsi::Array unpackStrings(jsi::Runtime &rt, const uint8_t *data, size_t len) {
  if (len < 4) throw jsi::JSError(rt, "Malformed packed string array");
  uint32_t count = readU32(data);
  size_t offset = 4;
  jsi::Array out(rt, count);
  for (uint32_t i = 0; i < count; ++i) {
    if (offset + 4 > len) throw jsi::JSError(rt, "Malformed packed string length");
    uint32_t slen = readU32(data + offset);
    offset += 4;
    if (offset + slen > len) throw jsi::JSError(rt, "Malformed packed string bytes");
    out.setValueAtIndex(rt, i, jsi::String::createFromUtf8(rt, data + offset, slen));
    offset += slen;
  }
  return out;
}

jsi::Array unpackParts(jsi::Runtime &rt, const uint8_t *data, size_t len) {
  if (len < 4) throw jsi::JSError(rt, "Malformed packed duration parts");
  uint32_t count = readU32(data);
  size_t offset = 4;
  jsi::Array out(rt, static_cast<size_t>(count) * 2);
  for (uint32_t i = 0; i < count; ++i) {
    if (offset >= len) throw jsi::JSError(rt, "Truncated duration part type");
    uint8_t typeCode = data[offset++];
    jsi::Value metaVal;
    std::string customType;
    bool hasCustomType = false;
    if (typeCode == 255) {
      if (offset + 4 > len) throw jsi::JSError(rt, "Truncated duration part type string length");
      uint32_t tlen = readU32(data + offset);
      offset += 4;
      if (offset + tlen > len) throw jsi::JSError(rt, "Truncated duration part type string");
      customType.assign(reinterpret_cast<const char *>(data + offset), tlen);
      hasCustomType = true;
      offset += tlen;
    } else if (typeCode >= kPartTypeCount) {
      throw jsi::JSError(rt, "Unknown duration part type code");
    }
    if (offset >= len) throw jsi::JSError(rt, "Truncated duration part unit");
    uint8_t unitCode = data[offset++];
    std::string customUnit;
    bool hasCustomUnit = false;
    if (unitCode == 255) {
      if (offset + 4 > len) throw jsi::JSError(rt, "Truncated duration part unit string length");
      uint32_t ulen = readU32(data + offset);
      offset += 4;
      if (offset + ulen > len) throw jsi::JSError(rt, "Truncated duration part unit string");
      customUnit.assign(reinterpret_cast<const char *>(data + offset), ulen);
      hasCustomUnit = true;
      offset += ulen;
    } else if (unitCode >= kPartUnitCount) {
      throw jsi::JSError(rt, "Unknown duration part unit code");
    }
    if (offset + 4 > len) throw jsi::JSError(rt, "Truncated duration part value length");
    uint32_t vlen = readU32(data + offset);
    offset += 4;
    if (offset + vlen > len) throw jsi::JSError(rt, "Truncated duration part value");
    auto valueStr = jsi::String::createFromUtf8(rt, data + offset, vlen);
    offset += vlen;
    if (!hasCustomType && !hasCustomUnit) {
      metaVal = jsi::Value(static_cast<double>((static_cast<uint32_t>(unitCode) << 8) | typeCode));
    } else {
      jsi::Array custom(rt, 2);
      custom.setValueAtIndex(rt, 0,
          hasCustomType ? jsi::String::createFromUtf8(rt, reinterpret_cast<const uint8_t *>(customType.data()), customType.size())
                        : jsi::String::createFromAscii(rt, kPartTypes[typeCode]));
      custom.setValueAtIndex(rt, 1,
          hasCustomUnit ? jsi::Value(jsi::String::createFromUtf8(rt, reinterpret_cast<const uint8_t *>(customUnit.data()), customUnit.size()))
                        : (unitCode == 0 ? jsi::Value::undefined() : jsi::Value(jsi::String::createFromAscii(rt, kPartUnits[unitCode]))));
      metaVal = std::move(custom);
    }
    const size_t base = static_cast<size_t>(i) * 2;
    out.setValueAtIndex(rt, base, std::move(metaVal));
    out.setValueAtIndex(rt, base + 1, std::move(valueStr));
  }
  return out;
}

FormatjsDurationValue extractDurationValue(jsi::Runtime &rt, const jsi::Value *args) {
  FormatjsDurationValue value{};
  for (size_t i = 0; i < 10; ++i) {
    if (!args[i + 1].isNumber()) throw jsi::JSError(rt, "Expected numeric duration field");
    value.values[i] = args[i + 1].asNumber();
  }
  value.defined = static_cast<uint16_t>(index(rt, args[11], 1023));
  return value;
}
} // namespace

void installDurationFormat(jsi::Runtime &runtime, jsi::Object &extensions) {
  FormatjsDurationRegistry *raw = nullptr;
  if (formatjs_duration_registry_create(&raw) != 0)
    throw jsi::JSError(runtime, "Cannot create DurationFormat context");
  auto registry = std::make_shared<Registry>(raw, formatjs_duration_registry_destroy);
  jsi::Object bridge(runtime);
  hermes_bridge::bind(runtime, bridge, "nativeLoad", "durationLoad", 2,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2) throw jsi::JSError(rt, "Expected DurationFormat pack kind and JSON");
        auto data = text(rt, args[1]);
        return status(rt, formatjs_duration_registry_load(registry->get(), index(rt, args[0], 1), bytesOf(data), data.size()));
      });
  hermes_bridge::bind(runtime, bridge, "nativeUnits", "durationUnits", 1,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 1) throw jsi::JSError(rt, "Expected DurationFormat unit JSON");
        auto data = text(rt, args[0]);
        return status(rt, formatjs_duration_registry_units(registry->get(), bytesOf(data), data.size()));
      });
  hermes_bridge::bind(runtime, bridge, "nativeInfo", "durationInfo", 0,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *, size_t) -> jsi::Value {
        Bytes bytes;
        return result(rt, formatjs_duration_info(&bytes.value), bytes);
      });
  hermes_bridge::bind(runtime, bridge, "nativeSupportedTyped", "durationSupportedTyped", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2) throw jsi::JSError(rt, "Expected DurationFormat supportedLocalesOf arguments");
        LocalesBuffer locales;
        locales.extract(rt, args[0]);
        uint8_t lookup = byteArg(rt, args[1]);
        Bytes bytes;
        auto code = formatjs_duration_supported_typed(locales.data, locales.len, lookup, &bytes.value);
        if (code != 0) return status(rt, code);
        return unpackStrings(rt, bytes.value.data, bytes.value.len);
      });
  hermes_bridge::bind(runtime, bridge, "nativeBeginTyped", "durationBeginTyped", 3,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 3) throw jsi::JSError(rt, "Expected 3 DurationFormat begin arguments");
        LocalesBuffer locales;
        locales.extract(rt, args[0]);
        uint8_t localeMatcher = byteArg(rt, args[1]);
        std::string numberingSystem;
        const uint8_t *nsPtr = nullptr;
        size_t nsLen = 0;
        if (args[2].isString()) {
          numberingSystem = args[2].asString(rt).utf8(rt);
          nsPtr = bytesOf(numberingSystem);
          nsLen = numberingSystem.size();
        }
        FormatjsDurationConstruction *rawConstruction = nullptr;
        auto code = formatjs_duration_begin_typed(
            registry->get(), locales.data, locales.len, localeMatcher, nsPtr, nsLen, &rawConstruction);
        Construction construction(rawConstruction, formatjs_duration_construction_destroy);
        if (code != 0) return status(rt, code);
        return jsi::Object::createFromHostObject(rt, std::make_shared<ConstructionRecord>(std::move(construction)));
      });
  hermes_bridge::bind(runtime, bridge, "nativeFinishTyped", "durationFinishTyped", 5,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 5) throw jsi::JSError(rt, "Expected 5 DurationFormat finish arguments");
        auto construction = record<ConstructionRecord>(rt, args[0]);
        FormatjsDurationOptions opts{};
        opts.style = byteArg(rt, args[1]);
        uint32_t stylesBits = u32Arg(rt, args[2]);
        uint32_t displaysBits = u32Arg(rt, args[3]);
        for (size_t i = 0; i < 10; ++i) {
          opts.unit_styles[i] = static_cast<uint8_t>((stylesBits >> (i * 3)) & 7);
          opts.unit_displays[i] = static_cast<uint8_t>((displaysBits >> (i * 2)) & 3);
        }
        if (args[4].isNumber()) {
          opts.has_fractional_digits = 1;
          opts.fractional_digits = args[4].asNumber();
        } else if (!args[4].isUndefined()) {
          throw jsi::JSError(rt, "Expected numeric or undefined fractionalDigits");
        }
        FormatjsDurationHandle *rawHandle = nullptr;
        auto code = formatjs_duration_finish_typed(construction->handle.get(), &opts, &rawHandle);
        Handle handle(rawHandle, formatjs_duration_destroy);
        if (code != 0) return status(rt, code);
        return jsi::Object::createFromHostObject(rt, std::make_shared<DurationRecord>(std::move(handle)));
      });
  hermes_bridge::bind(runtime, bridge, "nativeCreateTyped", "durationCreateTyped", 7,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 7) throw jsi::JSError(rt, "Expected 7 DurationFormat create arguments");
        LocalesBuffer locales;
        locales.extract(rt, args[0]);
        std::string numberingSystem;
        FormatjsDurationOptions opts{};
        opts.locale_matcher = byteArg(rt, args[1]);
        if (args[2].isString()) {
          numberingSystem = args[2].asString(rt).utf8(rt);
          opts.numbering_system = bytesOf(numberingSystem);
          opts.numbering_system_len = numberingSystem.size();
        }
        opts.style = byteArg(rt, args[3]);
        uint32_t stylesBits = u32Arg(rt, args[4]);
        uint32_t displaysBits = u32Arg(rt, args[5]);
        for (size_t i = 0; i < 10; ++i) {
          opts.unit_styles[i] = static_cast<uint8_t>((stylesBits >> (i * 3)) & 7);
          opts.unit_displays[i] = static_cast<uint8_t>((displaysBits >> (i * 2)) & 3);
        }
        if (args[6].isNumber()) {
          opts.has_fractional_digits = 1;
          opts.fractional_digits = args[6].asNumber();
        } else if (!args[6].isUndefined()) {
          throw jsi::JSError(rt, "Expected numeric or undefined fractionalDigits");
        }
        FormatjsDurationHandle *rawHandle = nullptr;
        auto code = formatjs_duration_create_typed(registry->get(), locales.data, locales.len, &opts, &rawHandle);
        Handle handle(rawHandle, formatjs_duration_destroy);
        if (code != 0) return status(rt, code);
        return jsi::Object::createFromHostObject(rt, std::make_shared<DurationRecord>(std::move(handle)));
      });
  hermes_bridge::bind(runtime, bridge, "nativeResolvedTyped", "durationResolvedTyped", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[1].isObject()) throw jsi::JSError(rt, "Expected DurationFormat instance and builder");
        auto model = record<DurationRecord>(rt, args[0]);
        auto make = args[1].asObject(rt).asFunction(rt);
        FormatjsDurationResolved resolved{};
        auto code = formatjs_duration_resolved_typed(model->handle.get(), &resolved);
        if (code != 0) return status(rt, code);
        uint32_t stylesBits = 0;
        uint32_t displaysBits = 0;
        for (size_t i = 0; i < 10; ++i) {
          stylesBits |= static_cast<uint32_t>(resolved.unit_styles[i] & 7) << (i * 3);
          displaysBits |= static_cast<uint32_t>(resolved.unit_displays[i] & 1) << i;
        }
        return make.call(rt,
            jsi::String::createFromUtf8(rt, resolved.locale, resolved.locale_len),
            jsi::String::createFromUtf8(rt, resolved.numbering_system, resolved.numbering_system_len),
            jsi::Value(static_cast<double>(resolved.style)),
            jsi::Value(static_cast<double>(stylesBits)),
            jsi::Value(static_cast<double>(displaysBits)),
            jsi::Value(static_cast<double>(resolved.fractional_digits)));
      });
  hermes_bridge::bind(runtime, bridge, "nativeFormatUtf8", "durationFormatUtf8", 12,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 12) throw jsi::JSError(rt, "Expected DurationFormat handle and 11 value arguments");
        auto model = record<DurationRecord>(rt, args[0]);
        auto value = extractDurationValue(rt, args);
        Bytes bytes;
        return result(rt, formatjs_duration_format_utf8(model->handle.get(), &value, &bytes.value), bytes);
      });
  hermes_bridge::bind(runtime, bridge, "nativeFormatParts", "durationFormatParts", 12,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 12)
          throw jsi::JSError(rt, "Expected DurationFormat handle and 11 value arguments");
        auto model = record<DurationRecord>(rt, args[0]);
        auto value = extractDurationValue(rt, args);
        Bytes bytes;
        auto code = formatjs_duration_format_to_parts_packed(model->handle.get(), &value, &bytes.value);
        if (code != 0) return status(rt, code);
        return unpackParts(rt, bytes.value.data, bytes.value.len);
      });
  extensions.getPropertyAsFunction(runtime, "IntlDurationFormat").call(runtime, bridge);
}
void installDurationFormat(jsi::Runtime &runtime) {
  auto extensions = hermes_bridge::factory(runtime, wrapperSource, "formatjs:DurationFormat", "IntlDurationFormat");
  installDurationFormat(runtime, extensions);
}
} // namespace formatjs
