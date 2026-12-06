#include <formatjs/hermes/bridge.h>
#include <formatjs/hermes/intl_segmenter.h>
#include <formatjs/intl/segmenter.h>

#include <array>
#include <cmath>
#include <cstdint>
#include <cstring>
#include <limits>
#include <memory>
#include <string>
#include <utility>
#include <vector>

namespace formatjs {
namespace jsi = facebook::jsi;
namespace {
constexpr char wrapperSource[] =
#include "segmenter.inc"
    ;
using Model = hermes_bridge::Record<FormatjsSegmenterHandle, formatjs_segmenter_destroy>;
using Segments = hermes_bridge::Record<FormatjsSegmentsHandle, formatjs_segments_destroy>;
using Cursor = hermes_bridge::Record<FormatjsSegmentCursorHandle, formatjs_segment_cursor_destroy>;
using Bytes = hermes_bridge::Buffer<FormatjsSegmenterBytes, formatjs_segmenter_bytes_free>;
using hermes_bridge::bytesOf;

constexpr const char *kGranularity[] = {"grapheme", "word", "sentence"};
constexpr size_t kPackedLimit = size_t{1} << 25;

uint8_t byteArgument(jsi::Runtime &rt, const jsi::Value *args, size_t count, size_t index) {
  if (index >= count || !args[index].isNumber())
    throw jsi::JSError(rt, "Expected Segmenter numeric argument");
  double raw = args[index].asNumber();
  if (raw < 0 || raw > 255) throw jsi::JSError(rt, "Segmenter numeric argument out of range");
  return static_cast<uint8_t>(raw);
}

struct LocalesBuffer {
  std::array<std::string, 4> inlineStrings;
  std::array<FormatjsSegmenterSlice, 4> inlineSlices;
  std::vector<std::string> heapStrings;
  std::vector<FormatjsSegmenterSlice> heapSlices;
  const FormatjsSegmenterSlice *data = nullptr;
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

jsi::Value span(jsi::Runtime &rt, int32_t status, const SegmenterSpan &value) {
  if (status == 1) return jsi::Value::undefined();
  if (status != 0) throw jsi::JSError(rt, "Rust Segmenter bridge failed");
  size_t len = value.end - value.start;
  if (value.start < kPackedLimit && len < kPackedLimit) {
    uint64_t packed = (static_cast<uint64_t>(value.start) << 27) |
                      (static_cast<uint64_t>(len) << 2) |
                      static_cast<uint64_t>(value.word_like + 1);
    return jsi::Value(static_cast<double>(packed));
  }
  jsi::Array result(rt, 3);
  result.setValueAtIndex(rt, 0, static_cast<double>(value.start));
  result.setValueAtIndex(rt, 1, static_cast<double>(value.end));
  result.setValueAtIndex(rt, 2, value.word_like);
  return result;
}

template <typename T>
std::shared_ptr<T> record(jsi::Runtime &rt, const jsi::Value &value) {
  return hermes_bridge::record<T>(rt, value, "Expected Segmenter record", "Invalid Segmenter record");
}

template <typename T, typename P>
jsi::Value owned(jsi::Runtime &rt, int32_t status, P *raw) {
  // Take ownership before constructing a JS object, including allocation failure.
  typename T::Pointer guard(raw, T::destroy);
  if (status == 1) return jsi::Value(status);
  if (status != 0) throw jsi::JSError(rt, "Rust Segmenter allocation failed");
  return jsi::Object::createFromHostObject(rt, std::make_shared<T>(std::move(guard)));
}
} // namespace

void installSegmenter(jsi::Runtime &runtime, jsi::Object &extensions) {
  jsi::Object bridge(runtime);
  hermes_bridge::bind(runtime, bridge, "nativeCreateTyped", "segmenterCreateTyped", 3,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 3) throw jsi::JSError(rt, "Expected Segmenter create arguments");
        LocalesBuffer locales;
        locales.extract(rt, args[0]);
        uint8_t lookup = byteArgument(rt, args, count, 1);
        uint8_t granularity = byteArgument(rt, args, count, 2);
        FormatjsSegmenterHandle *raw = nullptr;
        auto status = formatjs_segmenter_create_typed(locales.data, locales.len, lookup, granularity, &raw);
        return owned<Model>(rt, status, raw);
      });
  hermes_bridge::bind(runtime, bridge, "nativeSupportedTyped", "segmenterSupportedTyped", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2) throw jsi::JSError(rt, "Expected Segmenter supportedLocalesOf arguments");
        LocalesBuffer locales;
        locales.extract(rt, args[0]);
        uint8_t lookup = byteArgument(rt, args, count, 1);
        Bytes bytes;
        auto status = formatjs_segmenter_supported_typed(locales.data, locales.len, lookup, &bytes.value);
        if (status == 1) return jsi::Value(status);
        if (status != 0) throw jsi::JSError(rt, "Rust Segmenter bridge failed");
        return unpackStrings(rt, bytes.value.data, bytes.value.len);
      });
  hermes_bridge::bind(runtime, bridge, "nativeResolvedTyped", "segmenterResolvedTyped", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[1].isObject()) throw jsi::JSError(rt, "Expected Segmenter model and builder");
        auto model = record<Model>(rt, args[0]);
        auto make = args[1].asObject(rt).asFunction(rt);
        FormatjsSegmenterResolved resolved{};
        auto status = formatjs_segmenter_resolved_typed(model->handle.get(), &resolved);
        if (status != 0) throw jsi::JSError(rt, "Rust Segmenter bridge failed");
        return make.call(rt,
            jsi::String::createFromUtf8(rt, resolved.locale, resolved.locale_len),
            jsi::String::createFromAscii(rt, kGranularity[resolved.granularity]));
      });
  hermes_bridge::bind(runtime, bridge, "nativeSegment", "segmenterSegment", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[1].isString()) throw jsi::JSError(rt, "Expected Segmenter model/string");
        auto model = record<Model>(rt, args[0]);
        auto data = args[1].asString(rt).utf16(rt);
        FormatjsSegmentsHandle *raw = nullptr;
        auto status = formatjs_segmenter_segment_units(model->handle.get(),
            reinterpret_cast<const uint16_t *>(data.data()), data.size(), &raw);
        return owned<Segments>(rt, status, raw);
      });
  hermes_bridge::bind(runtime, bridge, "nativeContaining", "segmenterContaining", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[1].isNumber()) throw jsi::JSError(rt, "Expected Segments/index");
        auto segments = record<Segments>(rt, args[0]);
        double index = args[1].asNumber();
        // Check before casting: no NaN, infinity, fractions or size_t overflow.
        if (!std::isfinite(index) || index < 0 || std::trunc(index) != index ||
            index >= static_cast<double>(std::numeric_limits<size_t>::max()))
          throw jsi::JSError(rt, "Invalid UTF-16 index");
        SegmenterSpan value{};
        return span(rt, formatjs_segments_containing_span(segments->handle.get(), static_cast<size_t>(index), &value), value);
      });
  hermes_bridge::bind(runtime, bridge, "nativeCursor", "segmenterCursor", 1,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 1) throw jsi::JSError(rt, "Expected Segments");
        auto segments = record<Segments>(rt, args[0]);
        FormatjsSegmentCursorHandle *raw = nullptr;
        auto status = formatjs_segments_cursor(segments->handle.get(), &raw);
        return owned<Cursor>(rt, status, raw);
      });
  hermes_bridge::bind(runtime, bridge, "nativeNext", "segmenterNext", 1,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 1) throw jsi::JSError(rt, "Expected Segmenter cursor");
        auto cursor = record<Cursor>(rt, args[0]);
        SegmenterSpan value{};
        return span(rt, formatjs_segment_cursor_next_span(cursor->handle.get(), &value), value);
      });
  extensions.getPropertyAsFunction(runtime, "IntlSegmenter").call(runtime, bridge);
}
void installSegmenter(jsi::Runtime &runtime) {
  auto extensions = hermes_bridge::factory(runtime, wrapperSource, "formatjs:Segmenter", "IntlSegmenter");
  installSegmenter(runtime, extensions);
}
} // namespace formatjs
