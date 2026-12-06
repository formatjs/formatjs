#include <formatjs/hermes/bridge.h>
#include <formatjs/hermes/intl_listformat.h>
#include <formatjs/intl/listformat.h>

#include <array>
#include <cstdint>
#include <string>
#include <utility>
#include <vector>

namespace formatjs {
namespace jsi = facebook::jsi;
namespace {
constexpr char wrapperSource[] =
#include "listformat.inc"
    ;
using Model = hermes_bridge::Record<FormatjsListHandle, formatjs_list_destroy>;
using Snapshot = hermes_bridge::Record<FormatjsListSnapshot, formatjs_list_snapshot_destroy>;
using Bytes = hermes_bridge::Buffer<FormatjsListBytes, formatjs_list_bytes_free>;
using Units = hermes_bridge::Buffer<FormatjsListUnits, formatjs_list_units_free>;
using Registry = std::unique_ptr<FormatjsListRegistry, decltype(&formatjs_list_registry_destroy)>;
constexpr hermes_bridge::Policy results{2, "Rust ListFormat bridge failed"};

constexpr char buildListPartsSource[] = R"js(
(function () {
  'use strict'
  const define = Object.defineProperty
  const desc = {
    __proto__: null,
    value: undefined,
    writable: true,
    enumerable: true,
    configurable: true,
  }
  return function buildListParts(target, startIndex) {
    const n = (arguments.length - 2) >>> 1
    if (target === undefined) {
      switch (n) {
        case 0:
          return []
        case 1:
          return [{type: arguments[2], value: arguments[3]}]
        case 2:
          return [
            {type: arguments[2], value: arguments[3]},
            {type: arguments[4], value: arguments[5]},
          ]
        case 3:
          return [
            {type: arguments[2], value: arguments[3]},
            {type: arguments[4], value: arguments[5]},
            {type: arguments[6], value: arguments[7]},
          ]
        case 5:
          return [
            {type: arguments[2], value: arguments[3]},
            {type: arguments[4], value: arguments[5]},
            {type: arguments[6], value: arguments[7]},
            {type: arguments[8], value: arguments[9]},
            {type: arguments[10], value: arguments[11]},
          ]
        case 7:
          return [
            {type: arguments[2], value: arguments[3]},
            {type: arguments[4], value: arguments[5]},
            {type: arguments[6], value: arguments[7]},
            {type: arguments[8], value: arguments[9]},
            {type: arguments[10], value: arguments[11]},
            {type: arguments[12], value: arguments[13]},
            {type: arguments[14], value: arguments[15]},
          ]
      }
      target = []
      startIndex = 0
    }
    for (let i = 0; i < n; i++) {
      desc.value = {
        type: arguments[2 + (i << 1)],
        value: arguments[3 + (i << 1)],
      }
      define(target, startIndex + i, desc)
    }
    return target
  }
})()
)js";

jsi::Value decodeListParts(jsi::Runtime &rt, const jsi::Function &buildParts,
                           const uint16_t *data, size_t len) {
  size_t count = 0;
  for (size_t pos = 0; pos < len;) {
    if (pos + 3 > len) throw jsi::JSError(rt, "Malformed ListFormat packed parts");
    const size_t partLen = (static_cast<size_t>(data[pos + 1]) << 16) | static_cast<size_t>(data[pos + 2]);
    pos += 3;
    if (pos + partLen > len) throw jsi::JSError(rt, "Malformed ListFormat packed part payload");
    pos += partLen;
    ++count;
  }
  if (count == 0) return jsi::Array(rt, 0);
  if (count <= 7) {
    jsi::Value args[16];
    args[0] = jsi::Value::undefined();
    args[1] = jsi::Value(0);
    size_t argIndex = 2;
    for (size_t pos = 0; pos < len;) {
      const uint16_t kind = data[pos];
      const size_t partLen = (static_cast<size_t>(data[pos + 1]) << 16) | static_cast<size_t>(data[pos + 2]);
      pos += 3;
      args[argIndex++] = jsi::String::createFromAscii(rt, kind == 0 ? "element" : "literal", 7);
      args[argIndex++] = jsi::String::createFromUtf16(rt, reinterpret_cast<const char16_t *>(data + pos), partLen);
      pos += partLen;
    }
    return buildParts.call(rt, static_cast<const jsi::Value *>(args), argIndex);
  }
  constexpr size_t kChunk = 64;
  jsi::Value out = jsi::Value::undefined();
  std::vector<jsi::Value> args;
  args.reserve(2 + kChunk * 2);
  size_t written = 0;
  for (size_t pos = 0; pos < len;) {
    args.clear();
    args.push_back(std::move(out));
    args.push_back(jsi::Value(static_cast<double>(written)));
    size_t chunkCount = 0;
    while (pos < len && chunkCount < kChunk) {
      const uint16_t kind = data[pos];
      const size_t partLen = (static_cast<size_t>(data[pos + 1]) << 16) | static_cast<size_t>(data[pos + 2]);
      pos += 3;
      args.push_back(jsi::String::createFromAscii(rt, kind == 0 ? "element" : "literal", 7));
      args.push_back(jsi::String::createFromUtf16(rt, reinterpret_cast<const char16_t *>(data + pos), partLen));
      pos += partLen;
      ++chunkCount;
    }
    out = buildParts.call(rt, static_cast<const jsi::Value *>(args.data()), args.size());
    written += chunkCount;
  }
  return out;
}

template <typename Fn>
int32_t withLocaleSlices(jsi::Runtime &rt, const jsi::Value &arg, Fn &&fn) {
  auto list = arg.asObject(rt).asArray(rt);
  const size_t length = list.size(rt);
  if (length == 0) {
    return fn(nullptr, 0);
  }
  if (length == 1) {
    auto item = list.getValueAtIndex(rt, 0);
    if (!item.isString()) throw jsi::JSError(rt, "Expected ListFormat locale string");
    auto tag = item.asString(rt).utf8(rt);
    FormatjsListLocaleSlice slice{hermes_bridge::bytesOf(tag), tag.size()};
    return fn(&slice, 1);
  }
  std::vector<std::string> owned;
  std::vector<FormatjsListLocaleSlice> slices;
  owned.reserve(length);
  slices.reserve(length);
  for (size_t i = 0; i < length; ++i) {
    auto item = list.getValueAtIndex(rt, i);
    if (!item.isString()) throw jsi::JSError(rt, "Expected ListFormat locale string");
    owned.push_back(item.asString(rt).utf8(rt));
  }
  for (const auto &tag : owned) slices.push_back(FormatjsListLocaleSlice{hermes_bridge::bytesOf(tag), tag.size()});
  return fn(slices.data(), slices.size());
}

template <bool Parts, typename Call, typename Read>
jsi::Value callListValues(jsi::Runtime &rt, const std::shared_ptr<Model> &model,
                         size_t length, Read readValue, Call call,
                         const jsi::Function *buildParts = nullptr) {
  if (length == 0) {
    if constexpr (Parts) {
      return jsi::Array(rt, 0);
    } else {
      return jsi::String::createFromUtf16(rt, u"", 0);
    }
  }
  auto read = [&](size_t index) {
    decltype(auto) value = readValue(index);
    if (!value.isString()) throw jsi::JSError(rt, "Expected string list element");
    return value.asString(rt).utf16(rt);
  };
  std::array<std::u16string, 4> inlineValues;
  std::vector<std::u16string> heapValues;
  auto *values = inlineValues.data();
  if (length <= inlineValues.size()) {
    for (size_t i = 0; i < length; ++i) inlineValues[i] = read(i);
  } else {
    heapValues.reserve(length);
    for (size_t i = 0; i < length; ++i) heapValues.push_back(read(i));
    values = heapValues.data();
  }
  auto view = [&](size_t index) {
    return FormatjsListSlice{reinterpret_cast<const uint16_t *>(values[index].data()), values[index].size()};
  };
  std::array<FormatjsListSlice, 4> inlineSlices;
  std::vector<FormatjsListSlice> heapSlices;
  auto *slices = inlineSlices.data();
  if (length <= inlineSlices.size()) {
    for (size_t i = 0; i < length; ++i) inlineSlices[i] = view(i);
  } else {
    heapSlices.reserve(length);
    for (size_t i = 0; i < length; ++i) heapSlices.push_back(view(i));
    slices = heapSlices.data();
  }
  Units units;
  auto code = call(model->handle.get(), slices, length, &units.value);
  if (code != 0) return hermes_bridge::status(rt, code, results.accepted, results.failure);
  if constexpr (Parts) {
    return decodeListParts(rt, *buildParts, units.value.data, units.value.len);
  } else {
    return jsi::String::createFromUtf16(rt, reinterpret_cast<const char16_t *>(units.value.data), units.value.len);
  }
}
template <bool Parts, typename Call>
jsi::Value callList(jsi::Runtime &rt, const jsi::Value *args, size_t count, Call call,
                    const jsi::Function *buildParts = nullptr) {
  if (count != 2 || !args[0].isObject() || !args[1].isObject() || !args[1].asObject(rt).isArray(rt))
    throw jsi::JSError(rt, "Expected list record and string array");
  auto model = hermes_bridge::record<Model>(rt, args[0], "Expected list record", "Invalid list record");
  auto list = args[1].asObject(rt).getArray(rt);
  return callListValues<Parts>(rt, model, list.size(rt),
      [&](size_t index) { return list.getValueAtIndex(rt, index); }, call, buildParts);
}
template <bool Parts, typename Call>
jsi::Value callSmallList(jsi::Runtime &rt, const jsi::Value *args, size_t count, Call call,
                         const jsi::Function *buildParts = nullptr) {
  if (count < 1 || count > 5 || !args[0].isObject())
    throw jsi::JSError(rt, "Expected list record and up to four strings");
  auto model = hermes_bridge::record<Model>(rt, args[0], "Expected list record", "Invalid list record");
  return callListValues<Parts>(rt, model, count - 1,
      [&](size_t index) -> const jsi::Value & { return args[index + 1]; }, call, buildParts);
}

constexpr char buildListResolvedSource[] = R"js((function () {
  'use strict';
  const types = ['conjunction', 'disjunction', 'unit'];
  const styles = ['long', 'short', 'narrow'];
  return function buildListResolved(locale, kind, style) {
    return {locale: locale, type: types[kind], style: styles[style]};
  };
})())js";
} // namespace

void installListFormat(jsi::Runtime &runtime, jsi::Object &extensions) {
  FormatjsListRegistry *raw = nullptr;
  if (formatjs_list_registry_create(&raw) != 0) throw jsi::JSError(runtime, "Cannot create list locale registry");
  auto registry = std::make_shared<Registry>(raw, formatjs_list_registry_destroy);
  jsi::Object bridge(runtime);
  bridge.setProperty(runtime, "nativeLoad", hermes_bridge::load(runtime, "listLoad",
      "Expected list locale JSON", "Rust list locale load failed", formatjs_list_registry_load, registry));
  bridge.setProperty(runtime, "nativeInfo", hermes_bridge::json<0, Bytes>(runtime, "listInfo",
      nullptr, results, formatjs_list_registry_info, registry));
  bridge.setProperty(runtime, "nativeMatch", hermes_bridge::json<1, Bytes>(runtime, "listMatch",
      "Expected list locale match JSON", results, formatjs_list_registry_match, registry));
  hermes_bridge::bind(runtime, bridge, "nativeSupported", "listSupported", 2,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isBool())
          throw jsi::JSError(rt, "Expected list locales and lookup flag");
        uint8_t stackFlags[8];
        std::vector<uint8_t> heapFlags;
        size_t length = 0;
        const bool lookup = args[1].getBool();
        auto code = withLocaleSlices(rt, args[0], [&](const FormatjsListLocaleSlice *slices, size_t len) {
          length = len;
          uint8_t *flags = stackFlags;
          if (len > sizeof(stackFlags)) {
            heapFlags.resize(len);
            flags = heapFlags.data();
          }
          return formatjs_list_registry_supported_typed(registry->get(), slices, len, lookup, flags);
        });
        if (code != 0) return jsi::Value(-hermes_bridge::status(rt, code, results.accepted, results.failure).asNumber());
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
  hermes_bridge::bind(runtime, bridge, "nativeCapture", "listCapture", 2,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isBool())
          throw jsi::JSError(rt, "Expected list locales and lookup flag");
        FormatjsListSnapshot *handle = nullptr;
        auto code = withLocaleSlices(rt, args[0], [&](const FormatjsListLocaleSlice *slices, size_t len) {
          return formatjs_list_capture_typed(registry->get(), slices, len, args[1].getBool(), &handle);
        });
        return hermes_bridge::created<Snapshot>(rt, code, handle, results.accepted, results.failure);
      });
  hermes_bridge::bind(runtime, bridge, "nativeCreate", "listCreate", 3,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 3 || !args[0].isObject() || !args[1].isNumber() || !args[2].isNumber())
          throw jsi::JSError(rt, "Expected ListFormat snapshot, type and style");
        auto snapshot = hermes_bridge::record<Snapshot>(rt, args[0], "Expected ListFormat snapshot", "Invalid ListFormat snapshot");
        FormatjsListHandle *handle = nullptr;
        auto code = formatjs_list_create_from_snapshot_typed(
            snapshot->handle.get(), static_cast<uint8_t>(args[1].asNumber()), static_cast<uint8_t>(args[2].asNumber()), &handle);
        return hermes_bridge::created<Model>(rt, code, handle, 2, "Rust list construction failed");
      });
  hermes_bridge::bind(runtime, bridge, "nativeCreateDefault", "listCreateDefault", 1,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 1 || !args[0].isObject())
          throw jsi::JSError(rt, "Expected canonical list locales");
        FormatjsListHandle *handle = nullptr;
        auto code = withLocaleSlices(rt, args[0], [&](const FormatjsListLocaleSlice *slices, size_t len) {
          return formatjs_list_create_default_typed(registry->get(), slices, len, &handle);
        });
        return hermes_bridge::created<Model>(rt, code, handle, 2, "Rust default list construction failed");
      });
  hermes_bridge::bind(runtime, bridge, "nativeQuery", "listQuery", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isString()) throw jsi::JSError(rt, "Expected list record and query JSON");
        auto model = hermes_bridge::record<Model>(rt, args[0], "Expected list record and query JSON", "Invalid list record");
        auto data = args[1].asString(rt).utf8(rt);
        Bytes bytes;
        auto code = formatjs_list_query(model->handle.get(), hermes_bridge::bytesOf(data), data.size(), &bytes.value);
        return hermes_bridge::result(rt, code, bytes, results.accepted, results.failure);
      });
  auto buildParts = std::make_shared<jsi::Function>(
      runtime.evaluateJavaScript(
          std::make_shared<jsi::StringBuffer>(buildListPartsSource),
          "formatjs:ListFormatParts")
          .asObject(runtime)
          .asFunction(runtime));
  hermes_bridge::bind(runtime, bridge, "nativeFormat", "listFormat", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        return callList<false>(rt, args, count, formatjs_list_format);
      });
  hermes_bridge::bind(runtime, bridge, "nativeParts", "listParts", 2,
      [buildParts](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        return callList<true>(rt, args, count, formatjs_list_parts, buildParts.get());
      });
  hermes_bridge::bind(runtime, bridge, "nativeFormatSmall", "listFormatSmall", 5,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        return callSmallList<false>(rt, args, count, formatjs_list_format);
      });
  hermes_bridge::bind(runtime, bridge, "nativePartsSmall", "listPartsSmall", 5,
      [buildParts](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        return callSmallList<true>(rt, args, count, formatjs_list_parts, buildParts.get());
      });
  auto buildResolved = std::make_shared<jsi::Function>(
      runtime.evaluateJavaScript(
          std::make_shared<jsi::StringBuffer>(buildListResolvedSource),
          "formatjs:ListFormatResolved")
          .asObject(runtime)
          .asFunction(runtime));
  hermes_bridge::bind(runtime, bridge, "nativeResolvedOptions", "listResolvedOptions", 1,
      [buildResolved](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 1 || !args[0].isObject())
          throw jsi::JSError(rt, "Expected list record");
        auto model = hermes_bridge::record<Model>(rt, args[0], "Expected list record", "Invalid list record");
        FormatjsListResolvedOptions resolved{};
        auto code = formatjs_list_resolved_options(model->handle.get(), &resolved);
        if (code != 0) throw jsi::JSError(rt, results.failure);
        return buildResolved->call(
            rt,
            jsi::String::createFromUtf8(rt, resolved.locale_ptr, resolved.locale_len),
            jsi::Value(static_cast<double>(resolved.kind)),
            jsi::Value(static_cast<double>(resolved.style)));
      });
  extensions.getPropertyAsFunction(runtime, "IntlListFormat").call(runtime, bridge);
}

void installListFormat(jsi::Runtime &runtime) {
  auto extensions = hermes_bridge::factory(runtime, wrapperSource, "formatjs:ListFormat", "IntlListFormat");
  installListFormat(runtime, extensions);
}
} // namespace formatjs
