#include <formatjs/hermes/bridge.h>
#include <formatjs/hermes/intl_pluralrules.h>
#include <formatjs/intl/pluralrules.h>

#include <cstdint>
#include <string>
#include <vector>

namespace formatjs {
namespace jsi = facebook::jsi;
namespace {
constexpr char wrapperSource[] =
#include "pluralrules.inc"
    ;
using Model = hermes_bridge::Record<FormatjsPluralHandle, formatjs_plural_destroy>;
using Bytes = hermes_bridge::Buffer<FormatjsPluralBytes, formatjs_plural_bytes_free>;
using Registry = std::unique_ptr<FormatjsPluralRegistry, decltype(&formatjs_plural_registry_destroy)>;
constexpr hermes_bridge::Policy results{18, "Rust PluralRules bridge failed"};

template <typename Fn>
int32_t withLocaleSlices(jsi::Runtime &rt, const jsi::Value &arg, Fn &&fn) {
  if (arg.isUndefined()) {
    return fn(nullptr, 0);
  }
  if (arg.isString()) {
    auto tag = arg.asString(rt).utf8(rt);
    FormatjsPluralLocaleSlice slice{hermes_bridge::bytesOf(tag), tag.size()};
    return fn(&slice, 1);
  }
  auto list = arg.asObject(rt).asArray(rt);
  const size_t length = list.size(rt);
  if (length == 0) {
    return fn(nullptr, 0);
  }
  if (length == 1) {
    auto item = list.getValueAtIndex(rt, 0);
    if (!item.isString()) throw jsi::JSError(rt, "Expected PluralRules locale string");
    auto tag = item.asString(rt).utf8(rt);
    FormatjsPluralLocaleSlice slice{hermes_bridge::bytesOf(tag), tag.size()};
    return fn(&slice, 1);
  }
  std::vector<std::string> owned;
  std::vector<FormatjsPluralLocaleSlice> slices;
  owned.reserve(length);
  slices.reserve(length);
  for (size_t i = 0; i < length; ++i) {
    auto item = list.getValueAtIndex(rt, i);
    if (!item.isString()) throw jsi::JSError(rt, "Expected PluralRules locale string");
    owned.push_back(item.asString(rt).utf8(rt));
  }
  for (const auto &tag : owned) slices.push_back(FormatjsPluralLocaleSlice{hermes_bridge::bytesOf(tag), tag.size()});
  return fn(slices.data(), slices.size());
}
} // namespace

void installPluralRules(jsi::Runtime &runtime, jsi::Object &extensions) {
  FormatjsPluralRegistry *raw = nullptr;
  if (formatjs_plural_registry_create(&raw) != 0) throw jsi::JSError(runtime, "Cannot create plural locale registry");
  auto registry = std::make_shared<Registry>(raw, formatjs_plural_registry_destroy);
  jsi::Object bridge(runtime);
  bridge.setProperty(runtime, "nativeLoad", hermes_bridge::load(runtime, "pluralLoad",
      "Expected plural locale JSON", "Rust plural locale load failed", formatjs_plural_registry_load, registry));
  bridge.setProperty(runtime, "nativeInfo", hermes_bridge::json<0, Bytes>(runtime, "pluralInfo",
      nullptr, results, formatjs_plural_registry_info, registry));
  bridge.setProperty(runtime, "nativeMatch", hermes_bridge::json<1, Bytes>(runtime, "pluralMatch",
      "Expected plural locale match JSON", results, formatjs_plural_registry_match, registry));
  hermes_bridge::bind(runtime, bridge, "nativeSupported", "pluralSupported", 2,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isBool())
          throw jsi::JSError(rt, "Expected plural requested locales and lookup flag");
        uint8_t stackFlags[8];
        std::vector<uint8_t> heapFlags;
        size_t length = 0;
        const bool lookup = args[1].getBool();
        auto code = withLocaleSlices(rt, args[0], [&](const FormatjsPluralLocaleSlice *slices, size_t len) {
          length = len;
          uint8_t *flags = stackFlags;
          if (len > sizeof(stackFlags)) {
            heapFlags.resize(len);
            flags = heapFlags.data();
          }
          return formatjs_plural_registry_supported_typed(registry->get(), slices, len, lookup, flags);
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
  bridge.setProperty(runtime, "nativeCreate", hermes_bridge::create<2, Model>(runtime, "pluralCreate",
      "Expected plural locale and options JSON", {18, "Rust plural construction failed"}, formatjs_plural_create, registry));
  hermes_bridge::bind(runtime, bridge, "nativeNegotiate", "pluralNegotiate", 2,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || (!args[0].isUndefined() && !args[0].isString() && !args[0].isObject()) || !args[1].isBool())
          throw jsi::JSError(rt, "Expected plural locales and lookup flag");
        Bytes bytes;
        auto code = withLocaleSlices(rt, args[0], [&](const FormatjsPluralLocaleSlice *slices, size_t len) {
          return formatjs_plural_registry_negotiate_typed(registry->get(), slices, len, args[1].getBool(), &bytes.value);
        });
        return hermes_bridge::result(rt, code, bytes, results.accepted, results.failure);
      });
  hermes_bridge::bind(runtime, bridge, "nativeCreateTyped", "pluralCreateTyped", 14,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if ((count != 1 && count != 14) || !args[0].isString())
          throw jsi::JSError(rt, "Expected plural locale and optional typed options");
        auto locale = args[0].asString(rt).utf8(rt);
        FormatjsPluralHandle *handle = nullptr;
        int32_t code = 0;
        if (count == 1) {
          code = formatjs_plural_create_typed(registry->get(), hermes_bridge::bytesOf(locale), locale.size(), nullptr, &handle);
        } else {
          for (size_t i = 1; i < 14; ++i) {
            if (!args[i].isNumber()) throw jsi::JSError(rt, "Expected numeric plural option");
          }
          FormatjsPluralOptions opts{
              static_cast<uint8_t>(args[1].asNumber()),
              static_cast<uint8_t>(args[2].asNumber()),
              static_cast<uint8_t>(args[3].asNumber()),
              static_cast<uint8_t>(args[4].asNumber()),
              static_cast<uint8_t>(args[5].asNumber()),
              static_cast<uint8_t>(args[6].asNumber()),
              static_cast<uint8_t>(args[7].asNumber()),
              static_cast<uint8_t>(args[8].asNumber()),
              static_cast<uint8_t>(args[9].asNumber()),
              static_cast<uint8_t>(args[10].asNumber()),
              static_cast<uint8_t>(args[11].asNumber()),
              static_cast<uint8_t>(args[12].asNumber()),
              static_cast<uint16_t>(args[13].asNumber()),
          };
          code = formatjs_plural_create_typed(registry->get(), hermes_bridge::bytesOf(locale), locale.size(), &opts, &handle);
        }
        return hermes_bridge::created<Model>(rt, code, handle, 18, "Rust plural construction failed");
      });
  hermes_bridge::bind(runtime, bridge, "nativeQuery", "pluralQuery", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isString()) throw jsi::JSError(rt, "Expected plural record and query JSON");
        auto model = hermes_bridge::record<Model>(rt, args[0], "Expected plural record and query JSON", "Invalid plural record");
        auto data = args[1].asString(rt).utf8(rt);
        Bytes bytes;
        auto code = formatjs_plural_query(model->handle.get(), hermes_bridge::bytesOf(data), data.size(), &bytes.value);
        return hermes_bridge::result(rt, code, bytes, results.accepted, results.failure);
      });
  hermes_bridge::bind(runtime, bridge, "nativeSelectNumber", "pluralSelectNumber", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isNumber())
          throw jsi::JSError(rt, "Expected plural record and number");
        auto model = hermes_bridge::record<Model>(rt, args[0], "Expected plural record", "Invalid plural record");
        uint8_t category = 255;
        auto code = formatjs_plural_select_number(model->handle.get(), args[1].asNumber(), &category);
        if (code != 0) return jsi::Value(-hermes_bridge::status(rt, code, results.accepted, results.failure).asNumber());
        return jsi::Value(static_cast<double>(category));
      });
  hermes_bridge::bind(runtime, bridge, "nativeSelect", "pluralSelect", 4,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if ((count != 3 && count != 4) || !args[0].isObject() || !args[1].isString() || !args[2].isBool() || (count == 4 && !args[3].isBool()))
          throw jsi::JSError(rt, "Expected plural record, mathematical text and BigInt flag");
        auto model = hermes_bridge::record<Model>(rt, args[0], "Expected plural record", "Invalid plural record");
        auto value = args[1].asString(rt).utf8(rt);
        uint8_t category = 255;
        auto code = formatjs_plural_select_input(model->handle.get(), hermes_bridge::bytesOf(value), value.size(), args[2].getBool(), count == 4 && args[3].getBool(), &category);
        if (code != 0) return jsi::Value(-hermes_bridge::status(rt, code, results.accepted, results.failure).asNumber());
        return jsi::Value(static_cast<double>(category));
      });
  hermes_bridge::bind(runtime, bridge, "nativeSelectRangeNumbers", "pluralSelectRangeNumbers", 3,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 3 || !args[0].isObject() || !args[1].isNumber() || !args[2].isNumber())
          throw jsi::JSError(rt, "Expected plural record and numeric endpoints");
        auto model = hermes_bridge::record<Model>(rt, args[0], "Expected plural record", "Invalid plural record");
        uint8_t category = 255;
        auto code = formatjs_plural_select_range_numbers(model->handle.get(), args[1].asNumber(), args[2].asNumber(), &category);
        if (code != 0) return jsi::Value(-hermes_bridge::status(rt, code, results.accepted, results.failure).asNumber());
        return jsi::Value(static_cast<double>(category));
      });
  hermes_bridge::bind(runtime, bridge, "nativeSelectRange", "pluralSelectRange", 7,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if ((count != 5 && count != 7) || !args[0].isObject() || !args[1].isString() || !args[2].isString() || !args[3].isBool() || !args[4].isBool() || (count == 7 && (!args[5].isBool() || !args[6].isBool())))
          throw jsi::JSError(rt, "Expected plural record, endpoints and BigInt flags");
        auto model = hermes_bridge::record<Model>(rt, args[0], "Expected plural record", "Invalid plural record");
        auto start = args[1].asString(rt).utf8(rt);
        auto end = args[2].asString(rt).utf8(rt);
        uint8_t category = 255;
        auto code = formatjs_plural_select_range_input(model->handle.get(),
            hermes_bridge::bytesOf(start), start.size(), args[3].getBool(), count == 7 && args[5].getBool(),
            hermes_bridge::bytesOf(end), end.size(), args[4].getBool(), count == 7 && args[6].getBool(), &category);
        if (code != 0) return jsi::Value(-hermes_bridge::status(rt, code, results.accepted, results.failure).asNumber());
        return jsi::Value(static_cast<double>(category));
      });
  hermes_bridge::bind(runtime, bridge, "nativeResolvedOptions", "pluralResolvedOptions", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isObject())
          throw jsi::JSError(rt, "Expected plural record and builder");
        auto model = hermes_bridge::record<Model>(rt, args[0], "Expected plural record", "Invalid plural record");
        auto build = args[1].asObject(rt).asFunction(rt);
        FormatjsPluralResolvedOptions r{};
        auto code = formatjs_plural_resolved_options(model->handle.get(), &r);
        if (code != 0) throw jsi::JSError(rt, results.failure);
        const uint32_t cd = (r.compact_display == 255) ? 0u : (static_cast<uint32_t>(r.compact_display) + 1u);
        const uint32_t p0 =
            (static_cast<uint32_t>(r.kind) & 1u)
            | ((static_cast<uint32_t>(r.notation) & 3u) << 1)
            | ((cd & 3u) << 3)
            | ((static_cast<uint32_t>(r.digit_flags) & 15u) << 5)
            | ((static_cast<uint32_t>(r.categories_mask) & 63u) << 9)
            | ((static_cast<uint32_t>(r.rounding_mode) & 15u) << 15)
            | ((static_cast<uint32_t>(r.rounding_priority) & 3u) << 19)
            | ((static_cast<uint32_t>(r.trailing_zero_display) & 3u) << 21);
        const uint32_t p1 =
            (static_cast<uint32_t>(r.minimum_integer_digits) & 31u)
            | ((static_cast<uint32_t>(r.minimum_fraction_digits) & 127u) << 5)
            | ((static_cast<uint32_t>(r.maximum_fraction_digits) & 127u) << 12)
            | ((static_cast<uint32_t>(r.minimum_significant_digits) & 31u) << 19)
            | ((static_cast<uint32_t>(r.maximum_significant_digits) & 31u) << 24);
        return build.call(
            rt,
            jsi::String::createFromUtf8(rt, r.locale_ptr, r.locale_len),
            jsi::Value(static_cast<double>(p0)),
            jsi::Value(static_cast<double>(p1)),
            jsi::Value(static_cast<double>(r.rounding_increment)));
      });
  extensions.getPropertyAsFunction(runtime, "IntlPluralRules").call(runtime, bridge);
}

void installPluralRules(jsi::Runtime &runtime) {
  auto extensions = hermes_bridge::factory(runtime, wrapperSource, "formatjs:PluralRules", "IntlPluralRules");
  installPluralRules(runtime, extensions);
}
} // namespace formatjs
