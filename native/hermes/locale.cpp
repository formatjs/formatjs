#include <formatjs/hermes/bridge.h>
#include <formatjs/hermes/intl_locale.h>
#include <formatjs/intl/canonicalize.h>
#include <formatjs/intl/locale.h>

#include <array>
#include <cstdint>
#include <cstring>
#include <memory>
#include <string>
#include <utility>

namespace formatjs {
namespace jsi = facebook::jsi;
namespace {
constexpr char wrapperSource[] =
#include "locale.inc"
    ;

// The private WeakMap retains this HostObject. GC releases the Rust record;
// neither Rust nor the record owns a JSI value or a reference to the runtime.
using LocaleRecord = hermes_bridge::Record<FormatjsLocaleHandle, formatjs_locale_destroy>;
using Bytes = hermes_bridge::Buffer<FormatjsLocaleBytes, formatjs_locale_bytes_free>;
using CanonicalBytes = hermes_bridge::Buffer<FormatjsLocaleResult, formatjs_locale_result_free>;
using hermes_bridge::bytesOf;

uint32_t readU32(const uint8_t *ptr) {
  uint32_t value = 0;
  std::memcpy(&value, ptr, sizeof(value));
  return value;
}

void extractOptSlice(jsi::Runtime &rt, const jsi::Value &arg, std::string &storage, FormatjsLocaleSlice &slice) {
  if (arg.isUndefined()) {
    slice = {nullptr, 0};
    return;
  }
  if (!arg.isString()) throw jsi::JSError(rt, "Expected Locale option string or undefined");
  storage = arg.asString(rt).utf8(rt);
  slice = {bytesOf(storage), storage.size()};
}
} // namespace

jsi::Function prepareLocale(jsi::Runtime &runtime, jsi::Object &extensions) {
  auto canonicalize = hermes_bridge::json<1, CanonicalBytes>(runtime, "localeCanonicalTag", "Expected locale tag string", {0, "Rust locale canonicalization failed", true}, formatjs_canonicalize_locale);
  auto createTyped = jsi::Function::createFromHostFunction(
      runtime, jsi::PropNameID::forAscii(runtime, "localeCreateTyped"), 12,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if ((count != 1 && count != 12) || !args[0].isString())
          throw jsi::JSError(rt, "Expected Locale tag and optional typed options");
        auto tag = args[0].asString(rt).utf8(rt);
        FormatjsLocaleHandle *raw = nullptr;
        int32_t status = 0;
        if (count == 1) {
          status = formatjs_locale_create_typed(bytesOf(tag), tag.size(), nullptr, &raw);
        } else {
          std::array<std::string, 10> strings;
          FormatjsLocaleOptions opts{};
          extractOptSlice(rt, args[1], strings[0], opts.language);
          extractOptSlice(rt, args[2], strings[1], opts.script);
          extractOptSlice(rt, args[3], strings[2], opts.region);
          extractOptSlice(rt, args[4], strings[3], opts.variants);
          extractOptSlice(rt, args[5], strings[4], opts.calendar);
          extractOptSlice(rt, args[6], strings[5], opts.collation);
          extractOptSlice(rt, args[7], strings[6], opts.first_day_of_week);
          extractOptSlice(rt, args[8], strings[7], opts.hour_cycle);
          extractOptSlice(rt, args[9], strings[8], opts.case_first);
          extractOptSlice(rt, args[10], strings[9], opts.numbering_system);
          if (!args[11].isNumber()) throw jsi::JSError(rt, "Expected numeric option code");
          double num = args[11].asNumber();
          if (num < 0 || num > 2) throw jsi::JSError(rt, "Invalid numeric option code");
          opts.numeric = static_cast<uint8_t>(num);
          status = formatjs_locale_create_typed(bytesOf(tag), tag.size(), &opts, &raw);
        }
        std::unique_ptr<FormatjsLocaleHandle, decltype(&formatjs_locale_destroy)> handle(raw, formatjs_locale_destroy);
        if (status == 1) return jsi::Value::null();
        if (status != 0) throw jsi::JSError(rt, "Rust locale construction failed");
        return jsi::Object::createFromHostObject(rt, std::make_shared<LocaleRecord>(std::move(handle)));
      });
  auto propertiesPacked = jsi::Function::createFromHostFunction(
      runtime, jsi::PropNameID::forAscii(runtime, "localePropertiesPacked"), 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[1].isObject())
          throw jsi::JSError(rt, "Expected Locale record and builder");
        auto rec = hermes_bridge::record<LocaleRecord>(rt, args[0], "Expected Locale record", "Invalid Locale record");
        auto make = args[1].asObject(rt).asFunction(rt);
        Bytes bytes;
        if (formatjs_locale_properties_packed(rec->handle.get(), &bytes.value) != 0)
          throw jsi::JSError(rt, "Rust locale properties failed");
        const uint8_t *data = bytes.value.data;
        size_t len = bytes.value.len;
        if (len < 1) throw jsi::JSError(rt, "Malformed packed locale properties");
        bool numeric = data[0] != 0;
        size_t offset = 1;
        jsi::Value fields[13];
        for (size_t i = 0; i < 12; ++i) {
          if (offset + 4 > len) throw jsi::JSError(rt, "Truncated packed locale property length");
          uint32_t slen = readU32(data + offset);
          offset += 4;
          if (slen == 0xFFFFFFFFu) {
            fields[i] = jsi::Value::null();
          } else {
            if (offset + slen > len) throw jsi::JSError(rt, "Truncated packed locale property bytes");
            fields[i] = jsi::String::createFromUtf8(rt, data + offset, slen);
            offset += slen;
          }
        }
        fields[12] = jsi::Value(numeric);
        return make.call(rt, static_cast<const jsi::Value *>(fields), size_t{13});
      });
  auto textInfoTyped = jsi::Function::createFromHostFunction(
      runtime, jsi::PropNameID::forAscii(runtime, "localeTextInfoTyped"), 1,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 1) throw jsi::JSError(rt, "Expected Locale record");
        auto rec = hermes_bridge::record<LocaleRecord>(rt, args[0], "Expected Locale record", "Invalid Locale record");
        uint8_t dir = 0;
        if (formatjs_locale_text_info_typed(rec->handle.get(), &dir) != 0)
          throw jsi::JSError(rt, "Rust locale textInfo failed");
        return jsi::Value(static_cast<double>(dir));
      });
  auto weekInfoTyped = jsi::Function::createFromHostFunction(
      runtime, jsi::PropNameID::forAscii(runtime, "localeWeekInfoTyped"), 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[1].isObject())
          throw jsi::JSError(rt, "Expected Locale record and builder");
        auto rec = hermes_bridge::record<LocaleRecord>(rt, args[0], "Expected Locale record", "Invalid Locale record");
        auto make = args[1].asObject(rt).asFunction(rt);
        FormatjsLocaleWeekInfo info{};
        if (formatjs_locale_week_info_typed(rec->handle.get(), &info) != 0)
          throw jsi::JSError(rt, "Rust locale weekInfo failed");
        jsi::Array weekend(rt, info.weekend_len);
        for (uint8_t i = 0; i < info.weekend_len; ++i) {
          weekend.setValueAtIndex(rt, i, static_cast<double>(info.weekend[i]));
        }
        return make.call(rt, jsi::Value(static_cast<double>(info.first_day)), weekend);
      });
  auto query = jsi::Function::createFromHostFunction(
      runtime, jsi::PropNameID::forAscii(runtime, "localeQuery"), 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isString()) throw jsi::JSError(rt, "Expected Locale record and query JSON");
        auto object = args[0].asObject(rt);
        if (!object.isHostObject<LocaleRecord>(rt)) throw jsi::JSError(rt, "Invalid Locale record");
        auto record = object.getHostObject<LocaleRecord>(rt);
        auto request = args[1].asString(rt).utf8(rt);
        Bytes result;
        if (formatjs_locale_query(record->handle.get(), bytesOf(request), request.size(), &result.value) != 0) throw jsi::JSError(rt, "Rust locale query failed");
        return jsi::String::createFromUtf8(rt, result.value.data, result.value.len);
      });
  auto transform = jsi::Function::createFromHostFunction(
      runtime, jsi::PropNameID::forAscii(runtime, "localeTransform"), 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isNumber()) throw jsi::JSError(rt, "Expected Locale record and transform kind");
        auto kind = args[1].asNumber();
        if (kind != 0 && kind != 1) throw jsi::JSError(rt, "Invalid Locale transform kind");
        auto record = hermes_bridge::record<LocaleRecord>(rt, args[0], "Expected Locale record", "Invalid Locale record");
        FormatjsLocaleHandle *raw = nullptr;
        auto status = formatjs_locale_transform(record->handle.get(), static_cast<uint32_t>(kind), &raw);
        std::unique_ptr<FormatjsLocaleHandle, decltype(&formatjs_locale_destroy)> handle(raw, formatjs_locale_destroy);
        if (status != 0) throw jsi::JSError(rt, "Rust Locale transform failed");
        return jsi::Object::createFromHostObject(rt, std::make_shared<LocaleRecord>(std::move(handle)));
      });
  jsi::Object bridge(runtime);
  bridge.setProperty(runtime, "canonicalTag", std::move(canonicalize));
  bridge.setProperty(runtime, "nativeCreateTyped", std::move(createTyped));
  bridge.setProperty(runtime, "nativePropertiesPacked", std::move(propertiesPacked));
  bridge.setProperty(runtime, "nativeTextInfoTyped", std::move(textInfoTyped));
  bridge.setProperty(runtime, "nativeWeekInfoTyped", std::move(weekInfoTyped));
  bridge.setProperty(runtime, "nativeQuery", std::move(query));
  bridge.setProperty(runtime, "nativeTransform", std::move(transform));
  return extensions.getPropertyAsFunction(runtime, "IntlLocale")
      .call(runtime, bridge).asObject(runtime).asFunction(runtime);
}

jsi::Function prepareLocale(jsi::Runtime &runtime) {
  auto extensions = hermes_bridge::factory(runtime, wrapperSource, "formatjs:Locale", "IntlLocale");
  return prepareLocale(runtime, extensions);
}

void installLocale(jsi::Runtime &runtime, jsi::Object &extensions) {
  prepareLocale(runtime, extensions);
}

void installLocale(jsi::Runtime &runtime) {
  prepareLocale(runtime);
}
} // namespace formatjs
