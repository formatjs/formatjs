#include <formatjs/hermes/bridge.h>
#include <formatjs/hermes/intl_numberformat.h>
#include <formatjs/intl/numberformat.h>

#include <array>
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
#include "numberformat.inc"
    ;
using Handle = std::unique_ptr<FormatjsNumberHandle, decltype(&formatjs_number_destroy)>;
using ResolutionHandle = std::unique_ptr<FormatjsNumberResolution, decltype(&formatjs_number_resolution_destroy)>;
using Registry = std::unique_ptr<FormatjsNumberRegistry, decltype(&formatjs_number_registry_destroy)>;
using NumberRecord = hermes_bridge::Record<FormatjsNumberHandle, formatjs_number_destroy>;
using NumberResolutionRecord = hermes_bridge::Record<FormatjsNumberResolution, formatjs_number_resolution_destroy>;
using Bytes = hermes_bridge::Buffer<FormatjsNumberBytes, formatjs_number_bytes_free>;
using hermes_bridge::bytesOf;
jsi::Value result(jsi::Runtime &rt, int32_t status, const Bytes &bytes) {
  return hermes_bridge::result(rt, status, bytes, 18, "Rust NumberFormat bridge failed");
}
jsi::Value instance(jsi::Runtime &rt, int32_t status, FormatjsNumberHandle *raw) {
  Handle handle(raw, formatjs_number_destroy);
  if (status == 1 || status == 4) return jsi::Value(status);
  if (status != 0) throw jsi::JSError(rt, "Rust NumberFormat construction failed");
  return jsi::Object::createFromHostObject(rt, std::make_shared<NumberRecord>(std::move(handle)));
}
jsi::Value resolutionInstance(jsi::Runtime &rt, int32_t status, FormatjsNumberResolution *raw) {
  ResolutionHandle handle(raw, formatjs_number_resolution_destroy);
  if (status == 1 || status == 4) return jsi::Value(status);
  if (status != 0) throw jsi::JSError(rt, "Rust NumberFormat construction failed");
  return jsi::Object::createFromHostObject(rt, std::make_shared<NumberResolutionRecord>(std::move(handle)));
}
hermes_bridge::HostRef<NumberRecord> record(jsi::Runtime &rt, const jsi::Value &value) {
  return hermes_bridge::recordRef<NumberRecord>(rt, value, "Expected NumberFormat record", "Invalid NumberFormat record");
}
hermes_bridge::HostRef<NumberResolutionRecord> resolutionRecord(jsi::Runtime &rt, const jsi::Value &value) {
  return hermes_bridge::recordRef<NumberResolutionRecord>(rt, value, "Expected NumberFormat resolution", "Invalid NumberFormat resolution");
}
struct LocalesBuffer {
  std::array<std::string, 4> inlineStrings;
  std::array<FormatjsNumberSlice, 4> inlineSlices;
  std::vector<std::string> heapStrings;
  std::vector<FormatjsNumberSlice> heapSlices;
  const FormatjsNumberSlice *data = nullptr;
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
jsi::Value formatF64IntoJsi(jsi::Runtime &rt, const FormatjsNumberHandle *handle, double value) {
  uint8_t buf[128];
  size_t outLen = 0;
  Bytes overflow;
  auto status = formatjs_number_format_f64_into(handle, value, buf, sizeof(buf), &outLen, &overflow.value);
  if (status == 0) {
    if (overflow.value.data == nullptr) {
      return jsi::String::createFromUtf8(rt, buf, outLen);
    }
    return jsi::String::createFromUtf8(rt, overflow.value.data, overflow.value.len);
  }
  if (status == 1 || status == 4) return jsi::Value(status);
  throw jsi::JSError(rt, "Rust NumberFormat bridge failed");
}
jsi::Value decodeParts(jsi::Runtime &rt, int32_t status, const Bytes &bytes) {
  if (status == 1 || status == 4) return jsi::Value(status);
  if (status != 0) throw jsi::JSError(rt, "Rust NumberFormat bridge failed");
  const uint8_t *buf = bytes.value.data;
  size_t len = bytes.value.len;
  if (len < 4 || buf == nullptr) throw jsi::JSError(rt, "Invalid packed parts payload");
  uint32_t count = 0;
  std::memcpy(&count, buf, 4);
  size_t pos = 4;
  jsi::Array out(rt, count);
  auto typeProp = jsi::PropNameID::forAscii(rt, "type", 4);
  auto valueProp = jsi::PropNameID::forAscii(rt, "value", 5);
  for (uint32_t i = 0; i < count; ++i) {
    if (pos + 6 > len) throw jsi::JSError(rt, "Truncated packed parts payload");
    uint8_t kindLen = buf[pos];
    uint8_t sourceId = buf[pos + 1];
    uint32_t valLen = 0;
    std::memcpy(&valLen, buf + pos + 2, 4);
    pos += 6;
    if (pos + kindLen + valLen > len) throw jsi::JSError(rt, "Truncated packed parts entry");
    jsi::Object part(rt);
    part.setProperty(rt, typeProp, jsi::String::createFromUtf8(rt, buf + pos, kindLen));
    part.setProperty(rt, valueProp, jsi::String::createFromUtf8(rt, buf + pos + kindLen, valLen));
    if (sourceId != 0) {
      const char *source = sourceId == 1 ? "shared" : (sourceId == 2 ? "startRange" : "endRange");
      part.setProperty(rt, "source", jsi::String::createFromAscii(rt, source));
    }
    pos += kindLen + valLen;
    out.setValueAtIndex(rt, i, std::move(part));
  }
  return out;
}
jsi::Value decodeRangeParts(jsi::Runtime &rt, int32_t status, const Bytes &bytes) {
  if (status == 1 || status == 4) return jsi::Value(status);
  if (status != 0) throw jsi::JSError(rt, "Rust NumberFormat bridge failed");
  const uint8_t *buf = bytes.value.data;
  size_t len = bytes.value.len;
  if (len < 4 || buf == nullptr) throw jsi::JSError(rt, "Invalid packed parts payload");
  uint32_t count = 0;
  std::memcpy(&count, buf, 4);
  size_t pos = 4;
  jsi::Array out(rt, static_cast<size_t>(count) * 3);
  for (uint32_t i = 0; i < count; ++i) {
    if (pos + 6 > len) throw jsi::JSError(rt, "Truncated packed parts payload");
    uint8_t kindLen = buf[pos];
    uint8_t sourceId = buf[pos + 1];
    uint32_t valLen = 0;
    std::memcpy(&valLen, buf + pos + 2, 4);
    pos += 6;
    if (pos + kindLen + valLen > len) throw jsi::JSError(rt, "Truncated packed parts entry");
    size_t base = static_cast<size_t>(i) * 3;
    out.setValueAtIndex(rt, base, jsi::String::createFromUtf8(rt, buf + pos, kindLen));
    out.setValueAtIndex(rt, base + 1, jsi::String::createFromUtf8(rt, buf + pos + kindLen, valLen));
    out.setValueAtIndex(rt, base + 2, jsi::Value(static_cast<int>(sourceId)));
    pos += kindLen + valLen;
  }
  return out;
}
jsi::Value decodeStrings(jsi::Runtime &rt, int32_t status, const Bytes &bytes) {
  if (status == 1 || status == 4) return jsi::Value(status);
  if (status != 0) throw jsi::JSError(rt, "Rust NumberFormat bridge failed");
  const uint8_t *buf = bytes.value.data;
  size_t len = bytes.value.len;
  if (len < 4 || buf == nullptr) throw jsi::JSError(rt, "Invalid packed strings payload");
  uint32_t count = 0;
  std::memcpy(&count, buf, 4);
  size_t pos = 4;
  jsi::Array out(rt, count);
  for (uint32_t i = 0; i < count; ++i) {
    if (pos + 4 > len) throw jsi::JSError(rt, "Truncated packed strings payload");
    uint32_t strLen = 0;
    std::memcpy(&strLen, buf + pos, 4);
    pos += 4;
    if (pos + strLen > len) throw jsi::JSError(rt, "Truncated packed strings entry");
    out.setValueAtIndex(rt, i, jsi::String::createFromUtf8(rt, buf + pos, strLen));
    pos += strLen;
  }
  return out;
}
} // namespace

void installNumberFormat(jsi::Runtime &runtime, jsi::Object &extensions) {
  FormatjsNumberRegistry *raw = nullptr;
  if (formatjs_number_registry_create(&raw) != 0) throw jsi::JSError(runtime, "Cannot create number locale registry");
  auto registry = std::make_shared<Registry>(raw, formatjs_number_registry_destroy);
  jsi::Object bridge(runtime);
  bridge.setProperty(runtime, "fallbackSymbol", hermes_bridge::intlFallbackSymbol(runtime));
  bridge.setProperty(runtime, "nativeLoad", hermes_bridge::load(runtime, "numberLoad", "Expected number locale JSON", "Rust number locale load failed", formatjs_number_registry_load, registry));
  bridge.setProperty(runtime, "nativeUnits", hermes_bridge::load(runtime, "numberUnits", "Expected number unit JSON", "Rust number unit load failed", formatjs_number_registry_units, registry));
  bridge.setProperty(runtime, "nativeInfo", hermes_bridge::json<0, Bytes>(runtime, "numberInfo", nullptr, {18, "Rust NumberFormat bridge failed"}, formatjs_number_registry_info, registry));
  bridge.setProperty(runtime, "nativeSupported", hermes_bridge::json<1, Bytes>(runtime, "numberSupported", "Expected NumberFormat JSON request", {18, "Rust NumberFormat bridge failed"}, formatjs_number_supported, registry));
  bridge.setProperty(runtime, "nativeResolve", hermes_bridge::create<1, NumberRecord>(runtime, "numberResolve", "Expected number locale options JSON", {18, "Rust NumberFormat construction failed"}, formatjs_number_resolve, registry));
  hermes_bridge::bind(runtime, bridge, "nativeCreate", "numberCreate", 2, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2 || !args[1].isString()) throw jsi::JSError(rt, "Expected number record and options JSON");
    auto seed = record(rt, args[0]);
    auto data = args[1].asString(rt).utf8(rt);
    FormatjsNumberHandle *raw = nullptr;
    auto status = formatjs_number_create(seed->handle.get(), bytesOf(data), data.size(), &raw);
    return instance(rt, status, raw);
  });
  hermes_bridge::bind(runtime, bridge, "nativeQuery", "numberQuery", 2, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2 || !args[1].isString()) throw jsi::JSError(rt, "Expected number record and query JSON");
    auto model = record(rt, args[0]);
    auto data = args[1].asString(rt).utf8(rt);
    Bytes bytes;
    return result(rt, formatjs_number_query(model->handle.get(), bytesOf(data), data.size(), &bytes.value), bytes);
  });
  hermes_bridge::bind(runtime, bridge, "nativeFormatNumber", "numberFormatNumber", 2, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2 || !args[1].isNumber()) throw jsi::JSError(rt, "Expected number record and number");
    auto model = record(rt, args[0]);
    return formatF64IntoJsi(rt, model->handle.get(), args[1].asNumber());
  });
  hermes_bridge::bind(runtime, bridge, "nativeBindFormat", "numberBindFormat", 2, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2) throw jsi::JSError(rt, "Expected number record and fallback function");
    auto model = record(rt, args[0]);
    auto owner = model.owner;
    const FormatjsNumberHandle *rawHandle = model->handle.get();
    auto slow = std::make_shared<jsi::Function>(args[1].asObject(rt).asFunction(rt));
    return jsi::Function::createFromHostFunction(
        rt,
        jsi::PropNameID::forAscii(rt, "", 0),
        1,
        [owner = std::move(owner), rawHandle, slow = std::move(slow)](
            jsi::Runtime &rt,
            const jsi::Value &,
            const jsi::Value *args,
            size_t count) -> jsi::Value {
          if (count >= 1 && args[0].isNumber()) {
            auto out = formatF64IntoJsi(rt, rawHandle, args[0].asNumber());
            if (out.isString()) return out;
            return slow->call(rt, args[0]);
          }
          if (count > 0) return slow->call(rt, args[0]);
          return slow->call(rt, jsi::Value::undefined());
        });
  });
  hermes_bridge::bind(runtime, bridge, "nativeCreateDefault", "numberCreateDefault", 1, [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 1) throw jsi::JSError(rt, "Expected locales");
    LocalesBuffer locales;
    locales.extract(rt, args[0]);
    FormatjsNumberHandle *raw = nullptr;
    auto status = formatjs_number_create_default_typed(registry->get(), locales.data, locales.len, &raw);
    return instance(rt, status, raw);
  });
  hermes_bridge::bind(runtime, bridge, "nativeCreateFull", "numberCreateFull", 7, [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 7) throw jsi::JSError(rt, "Expected 7 packed number options arguments");
    LocalesBuffer locales;
    locales.extract(rt, args[0]);
    std::string nu;
    if (args[1].isString()) nu = args[1].asString(rt).utf8(rt);
    uint32_t flags = static_cast<uint32_t>(args[2].asNumber());
    uint32_t digits1 = static_cast<uint32_t>(args[3].asNumber());
    uint32_t digits2 = static_cast<uint32_t>(args[4].asNumber());
    std::string currency;
    if (args[5].isString()) currency = args[5].asString(rt).utf8(rt);
    std::string unit;
    if (args[6].isString()) unit = args[6].asString(rt).utf8(rt);
    auto unpackDigit = [](uint32_t bits, uint32_t shift, uint32_t mask) -> int16_t {
      uint32_t v = (bits >> shift) & mask;
      return v == 0 ? -1 : static_cast<int16_t>(v - 1);
    };
    FormatjsNumberOptions opts{};
    opts.style = static_cast<uint8_t>((flags >> 1) & 3);
    opts.currency = {bytesOf(currency), currency.size()};
    opts.currency_display = static_cast<uint8_t>((flags >> 3) & 3);
    opts.currency_sign = static_cast<uint8_t>((flags >> 5) & 1);
    opts.unit = {bytesOf(unit), unit.size()};
    opts.unit_display = static_cast<uint8_t>((flags >> 6) & 3);
    opts.notation = static_cast<uint8_t>((flags >> 8) & 3);
    opts.compact_display = static_cast<uint8_t>((flags >> 10) & 1);
    opts.use_grouping = static_cast<uint8_t>((flags >> 11) & 7);
    opts.sign_display = static_cast<uint8_t>((flags >> 14) & 7);
    opts.rounding_mode = static_cast<uint8_t>((flags >> 17) & 15);
    opts.rounding_priority = static_cast<uint8_t>((flags >> 21) & 3);
    opts.trailing_zero_display = static_cast<uint8_t>((flags >> 23) & 3);
    opts.minimum_integer_digits = unpackDigit(digits1, 0, 0x7F);
    opts.minimum_fraction_digits = unpackDigit(digits1, 7, 0x7F);
    opts.maximum_fraction_digits = unpackDigit(digits1, 14, 0x7F);
    opts.minimum_significant_digits = unpackDigit(digits1, 21, 0x7F);
    opts.maximum_significant_digits = unpackDigit(digits2, 0, 0x7F);
    opts.rounding_increment = unpackDigit(digits2, 7, 0x3FFF);
    FormatjsNumberHandle *raw = nullptr;
    auto status = formatjs_number_create_full_typed(
        registry->get(),
        locales.data,
        locales.len,
        (flags & 1) != 0,
        bytesOf(nu),
        nu.size(),
        &opts,
        &raw);
    return instance(rt, status, raw);
  });
  hermes_bridge::bind(runtime, bridge, "nativeResolveTyped", "numberResolveTyped", 3, [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 3 || !args[1].isBool()) throw jsi::JSError(rt, "Expected locales, lookup, numberingSystem");
    LocalesBuffer locales;
    locales.extract(rt, args[0]);
    std::string nu;
    if (args[2].isString()) nu = args[2].asString(rt).utf8(rt);
    FormatjsNumberResolution *raw = nullptr;
    auto status = formatjs_number_resolve_typed(registry->get(), locales.data, locales.len, args[1].getBool(), bytesOf(nu), nu.size(), &raw);
    return resolutionInstance(rt, status, raw);
  });
  hermes_bridge::bind(runtime, bridge, "nativeCreateTyped", "numberCreateTyped", 20, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 20) throw jsi::JSError(rt, "Expected 20 typed number options arguments");
    auto seed = resolutionRecord(rt, args[0]);
    std::string currency;
    if (args[2].isString()) currency = args[2].asString(rt).utf8(rt);
    std::string unit;
    if (args[5].isString()) unit = args[5].asString(rt).utf8(rt);
    auto optInt = [](const jsi::Value &v) -> int16_t {
      return v.isNumber() ? static_cast<int16_t>(v.asNumber()) : -1;
    };
    FormatjsNumberOptions opts{};
    opts.style = static_cast<uint8_t>(args[1].asNumber());
    opts.currency = {bytesOf(currency), currency.size()};
    opts.currency_display = static_cast<uint8_t>(args[3].asNumber());
    opts.currency_sign = static_cast<uint8_t>(args[4].asNumber());
    opts.unit = {bytesOf(unit), unit.size()};
    opts.unit_display = static_cast<uint8_t>(args[6].asNumber());
    opts.notation = static_cast<uint8_t>(args[7].asNumber());
    opts.compact_display = static_cast<uint8_t>(args[8].asNumber());
    opts.use_grouping = static_cast<uint8_t>(args[9].asNumber());
    opts.sign_display = static_cast<uint8_t>(args[10].asNumber());
    opts.rounding_mode = static_cast<uint8_t>(args[11].asNumber());
    opts.rounding_priority = static_cast<uint8_t>(args[12].asNumber());
    opts.trailing_zero_display = static_cast<uint8_t>(args[13].asNumber());
    opts.minimum_integer_digits = optInt(args[14]);
    opts.minimum_fraction_digits = optInt(args[15]);
    opts.maximum_fraction_digits = optInt(args[16]);
    opts.minimum_significant_digits = optInt(args[17]);
    opts.maximum_significant_digits = optInt(args[18]);
    opts.rounding_increment = optInt(args[19]);
    FormatjsNumberHandle *raw = nullptr;
    auto status = formatjs_number_create_typed(seed->handle.get(), &opts, &raw);
    return instance(rt, status, raw);
  });
  hermes_bridge::bind(runtime, bridge, "nativeFormatToPartsNumber", "numberFormatToPartsNumber", 2, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2 || !args[1].isNumber()) throw jsi::JSError(rt, "Expected number record and number");
    auto model = record(rt, args[0]);
    Bytes bytes;
    return decodeParts(rt, formatjs_number_format_to_parts_f64(model->handle.get(), args[1].asNumber(), &bytes.value), bytes);
  });
  hermes_bridge::bind(runtime, bridge, "nativeFormatToPartsInput", "numberFormatToPartsInput", 4, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 4 || !args[1].isString() || !args[2].isBool() || !args[3].isBool()) throw jsi::JSError(rt, "Expected number record, text, bigint, string");
    auto model = record(rt, args[0]);
    auto text = args[1].asString(rt).utf8(rt);
    Bytes bytes;
    return decodeParts(rt, formatjs_number_format_to_parts_input(model->handle.get(), bytesOf(text), text.size(), args[2].getBool(), args[3].getBool(), &bytes.value), bytes);
  });
  hermes_bridge::bind(runtime, bridge, "nativeResolvedOptions", "numberResolvedOptions", 2, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2) throw jsi::JSError(rt, "Expected number record and builder");
    auto model = record(rt, args[0]);
    FormatjsNumberResolved resolved{};
    auto status = formatjs_number_resolved_typed(model->handle.get(), &resolved);
    if (status == 1 || status == 4) return jsi::Value(status);
    if (status != 0) throw jsi::JSError(rt, "Rust NumberFormat bridge failed");
    auto builder = args[1].asObject(rt).asFunction(rt);
    jsi::Value argv[21] = {
      jsi::String::createFromUtf8(rt, resolved.locale.data, resolved.locale.len),
      jsi::String::createFromUtf8(rt, resolved.numbering_system.data, resolved.numbering_system.len),
      jsi::Value(static_cast<int>(resolved.style)),
      resolved.currency.len > 0 ? jsi::Value(jsi::String::createFromUtf8(rt, resolved.currency.data, resolved.currency.len)) : jsi::Value::undefined(),
      jsi::Value(static_cast<int>(resolved.currency_display)),
      jsi::Value(static_cast<int>(resolved.currency_sign)),
      resolved.unit.len > 0 ? jsi::Value(jsi::String::createFromUtf8(rt, resolved.unit.data, resolved.unit.len)) : jsi::Value::undefined(),
      jsi::Value(static_cast<int>(resolved.unit_display)),
      jsi::Value(static_cast<int>(resolved.minimum_integer_digits)),
      jsi::Value(static_cast<int>(resolved.minimum_fraction_digits)),
      jsi::Value(static_cast<int>(resolved.maximum_fraction_digits)),
      jsi::Value(static_cast<int>(resolved.minimum_significant_digits)),
      jsi::Value(static_cast<int>(resolved.maximum_significant_digits)),
      jsi::Value(static_cast<int>(resolved.use_grouping)),
      jsi::Value(static_cast<int>(resolved.notation)),
      jsi::Value(static_cast<int>(resolved.compact_display)),
      jsi::Value(static_cast<int>(resolved.sign_display)),
      jsi::Value(static_cast<int>(resolved.rounding_increment)),
      jsi::Value(static_cast<int>(resolved.rounding_mode)),
      jsi::Value(static_cast<int>(resolved.rounding_priority)),
      jsi::Value(static_cast<int>(resolved.trailing_zero_display)),
    };
    return builder.call(rt, static_cast<const jsi::Value *>(argv), static_cast<size_t>(21));
  });
  hermes_bridge::bind(runtime, bridge, "nativeSupportedTyped", "numberSupportedTyped", 2, [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2 || !args[1].isBool()) throw jsi::JSError(rt, "Expected locales and lookup");
    LocalesBuffer locales;
    locales.extract(rt, args[0]);
    Bytes bytes;
    return decodeStrings(rt, formatjs_number_supported_typed(registry->get(), locales.data, locales.len, args[1].getBool(), &bytes.value), bytes);
  });
  hermes_bridge::bind(runtime, bridge, "nativeFormatRangeNumber", "numberFormatRangeNumber", 3, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 3 || !args[1].isNumber() || !args[2].isNumber()) throw jsi::JSError(rt, "Expected number record and two numbers");
    auto model = record(rt, args[0]);
    Bytes bytes;
    return result(rt, formatjs_number_format_range_f64(model->handle.get(), args[1].asNumber(), args[2].asNumber(), &bytes.value), bytes);
  });
  hermes_bridge::bind(runtime, bridge, "nativeFormatRangeInput", "numberFormatRangeInput", 7, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 7 || !args[1].isString() || !args[2].isBool() || !args[3].isBool() || !args[4].isString() || !args[5].isBool() || !args[6].isBool()) throw jsi::JSError(rt, "Expected number record and two inputs");
    auto model = record(rt, args[0]);
    auto start = args[1].asString(rt).utf8(rt);
    auto end = args[4].asString(rt).utf8(rt);
    Bytes bytes;
    return result(rt, formatjs_number_format_range_input(model->handle.get(), bytesOf(start), start.size(), args[2].getBool(), args[3].getBool(), bytesOf(end), end.size(), args[5].getBool(), args[6].getBool(), &bytes.value), bytes);
  });
  hermes_bridge::bind(runtime, bridge, "nativeFormatRangeToPartsNumber", "numberFormatRangeToPartsNumber", 3, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 3 || !args[1].isNumber() || !args[2].isNumber()) throw jsi::JSError(rt, "Expected number record and two numbers");
    auto model = record(rt, args[0]);
    Bytes bytes;
    return decodeRangeParts(rt, formatjs_number_format_range_to_parts_f64(model->handle.get(), args[1].asNumber(), args[2].asNumber(), &bytes.value), bytes);
  });
  hermes_bridge::bind(runtime, bridge, "nativeFormatRangeToPartsInput", "numberFormatRangeToPartsInput", 7, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 7 || !args[1].isString() || !args[2].isBool() || !args[3].isBool() || !args[4].isString() || !args[5].isBool() || !args[6].isBool()) throw jsi::JSError(rt, "Expected number record and two inputs");
    auto model = record(rt, args[0]);
    auto start = args[1].asString(rt).utf8(rt);
    auto end = args[4].asString(rt).utf8(rt);
    Bytes bytes;
    return decodeRangeParts(rt, formatjs_number_format_range_to_parts_input(model->handle.get(), bytesOf(start), start.size(), args[2].getBool(), args[3].getBool(), bytesOf(end), end.size(), args[5].getBool(), args[6].getBool(), &bytes.value), bytes);
  });
  extensions.getPropertyAsFunction(runtime, "IntlNumberFormat").call(runtime, bridge);
}
void installNumberFormat(jsi::Runtime &runtime) {
  auto extensions = hermes_bridge::factory(runtime, wrapperSource, "formatjs:NumberFormat", "IntlNumberFormat");
  installNumberFormat(runtime, extensions);
}
} // namespace formatjs
