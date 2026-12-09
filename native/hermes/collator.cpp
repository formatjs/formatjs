#include <formatjs/hermes/bridge.h>
#include <formatjs/hermes/intl_collator.h>
#include <formatjs/intl/collator.h>

#include <array>
#include <cstdint>
#include <cstring>
#include <string>
#include <vector>

namespace formatjs {
namespace jsi = facebook::jsi;
namespace {
constexpr char wrapperSource[] =
#include "collator.inc"
    ;
using Model = hermes_bridge::Record<FormatjsCollatorHandle, formatjs_collator_destroy>;
using Bytes = hermes_bridge::Buffer<FormatjsCollatorBytes, formatjs_collator_bytes_free>;
using hermes_bridge::bytesOf;
constexpr hermes_bridge::Policy results{2, "Rust Collator bridge failed"};

constexpr const char *kUsage[] = {"sort", "search"};
constexpr const char *kSensitivity[] = {"base", "accent", "case", "variant"};
constexpr const char *kCaseFirst[] = {"upper", "lower", "false"};

uint8_t byteArgument(jsi::Runtime &rt, const jsi::Value *args, size_t count, size_t index) {
  if (index >= count || !args[index].isNumber())
    throw jsi::JSError(rt, "Expected Collator numeric argument");
  double raw = args[index].asNumber();
  if (raw < 0 || raw > 255) throw jsi::JSError(rt, "Collator numeric argument out of range");
  return static_cast<uint8_t>(raw);
}

struct LocalesBuffer {
  std::array<std::string, 4> inlineStrings;
  std::array<FormatjsCollatorSlice, 4> inlineSlices;
  std::vector<std::string> heapStrings;
  std::vector<FormatjsCollatorSlice> heapSlices;
  const FormatjsCollatorSlice *data = nullptr;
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
  jsi::Array result(rt, count);
  for (uint32_t i = 0; i < count; ++i) {
    if (offset + 4 > len) throw jsi::JSError(rt, "Malformed packed string length");
    uint32_t slen = readU32(data + offset);
    offset += 4;
    if (offset + slen > len) throw jsi::JSError(rt, "Malformed packed string bytes");
    result.setValueAtIndex(rt, i, jsi::String::createFromUtf8(rt, data + offset, slen));
    offset += slen;
  }
  return result;
}
} // namespace

void installCollator(jsi::Runtime &runtime, jsi::Object &extensions) {
  jsi::Object bridge(runtime);
  hermes_bridge::bind(runtime, bridge, "nativeCreateTyped", "collatorCreateTyped", 8,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 8) throw jsi::JSError(rt, "Expected 8 Collator create arguments");
        LocalesBuffer locales;
        locales.extract(rt, args[0]);
        std::string collation;
        FormatjsCollatorOptions opts{};
        opts.usage = byteArgument(rt, args, count, 1);
        opts.locale_matcher = byteArgument(rt, args, count, 2);
        if (args[3].isString()) {
          collation = args[3].asString(rt).utf8(rt);
          opts.collation = bytesOf(collation);
          opts.collation_len = collation.size();
        }
        opts.numeric = byteArgument(rt, args, count, 4);
        opts.case_first = byteArgument(rt, args, count, 5);
        opts.sensitivity = byteArgument(rt, args, count, 6);
        opts.ignore_punctuation = byteArgument(rt, args, count, 7);
        FormatjsCollatorHandle *raw = nullptr;
        auto code = formatjs_collator_create_typed(locales.data, locales.len, &opts, &raw);
        Model::Pointer handle(raw, Model::destroy);
        if (code != 0) return hermes_bridge::status(rt, code, 2, "Rust Collator construction failed");
        return jsi::Object::createFromHostObject(rt, std::make_shared<Model>(std::move(handle)));
      });
  hermes_bridge::bind(runtime, bridge, "nativeResolvedTyped", "collatorResolvedTyped", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isObject())
          throw jsi::JSError(rt, "Expected Collator record and builder");
        auto model = hermes_bridge::record<Model>(rt, args[0], "Expected Collator record", "Invalid Collator record");
        auto make = args[1].asObject(rt).asFunction(rt);
        FormatjsCollatorResolved resolved{};
        auto code = formatjs_collator_resolved_typed(model->handle.get(), &resolved);
        if (code != 0) return hermes_bridge::status(rt, code, 0, results.failure);
        return make.call(rt,
            jsi::String::createFromUtf8(rt, resolved.locale, resolved.locale_len),
            jsi::String::createFromAscii(rt, kUsage[resolved.usage]),
            jsi::String::createFromAscii(rt, kSensitivity[resolved.sensitivity]),
            jsi::Value(resolved.ignore_punctuation != 0),
            jsi::String::createFromUtf8(rt, resolved.collation, resolved.collation_len),
            jsi::Value(resolved.numeric != 0),
            jsi::String::createFromAscii(rt, kCaseFirst[resolved.case_first]));
      });
  hermes_bridge::bind(runtime, bridge, "nativeSupportedTyped", "collatorSupportedTyped", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2) throw jsi::JSError(rt, "Expected Collator supportedLocalesOf arguments");
        LocalesBuffer locales;
        locales.extract(rt, args[0]);
        uint8_t lookup = byteArgument(rt, args, count, 1);
        Bytes bytes;
        auto code = formatjs_collator_supported_typed(locales.data, locales.len, lookup, &bytes.value);
        if (code != 0) return hermes_bridge::status(rt, code, results.accepted, results.failure);
        return unpackStrings(rt, bytes.value.data, bytes.value.len);
      });
  hermes_bridge::bind(runtime, bridge, "nativeCompare", "collatorCompare", 3,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 3 || !args[0].isObject() || !args[1].isString() || !args[2].isString())
          throw jsi::JSError(rt, "Expected Collator record and strings");
        auto model = hermes_bridge::record<Model>(rt, args[0], "Expected Collator record", "Invalid Collator record");
        auto leftStr = args[1].asString(rt);
        auto rightStr = args[2].asString(rt);
        if (jsi::String::strictEquals(rt, leftStr, rightStr)) return jsi::Value(0.0);
        auto left = leftStr.utf16(rt);
        auto right = rightStr.utf16(rt);
        int8_t order = 0;
        auto code = formatjs_collator_compare(model->handle.get(),
            reinterpret_cast<const uint16_t *>(left.data()), left.size(),
            reinterpret_cast<const uint16_t *>(right.data()), right.size(), &order);
        if (code != 0) return hermes_bridge::status(rt, code, 0, results.failure);
        return jsi::Value(static_cast<double>(order));
      });
  extensions.getPropertyAsFunction(runtime, "IntlCollator").call(runtime, bridge);
}
void installCollator(jsi::Runtime &runtime) {
  auto extensions = hermes_bridge::factory(runtime, wrapperSource, "formatjs:Collator", "IntlCollator");
  installCollator(runtime, extensions);
}
} // namespace formatjs
