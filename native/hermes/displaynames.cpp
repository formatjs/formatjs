#include <formatjs/hermes/bridge.h>
#include <formatjs/hermes/intl_displaynames.h>
#include <formatjs/intl/displaynames.h>
#include <cstdint>
#include <string>
#include <vector>

namespace formatjs {
namespace jsi = facebook::jsi;
namespace {
constexpr char wrapperSource[] =
#include "displaynames.inc"
    ;
using Model = hermes_bridge::Record<FormatjsDisplayHandle, formatjs_display_destroy>;
using Snapshot = hermes_bridge::Record<FormatjsDisplaySnapshot, formatjs_display_snapshot_destroy>;
using Bytes = hermes_bridge::Buffer<FormatjsDisplayBytes, formatjs_display_bytes_free>;
using Registry = std::unique_ptr<FormatjsDisplayRegistry, decltype(&formatjs_display_registry_destroy)>;
constexpr hermes_bridge::Policy results{18, "Rust DisplayNames bridge failed"};
} // namespace

void installDisplayNames(jsi::Runtime &runtime, jsi::Object &extensions) {
  FormatjsDisplayRegistry *raw = nullptr;
  if (formatjs_display_registry_create(&raw) != 0) throw jsi::JSError(runtime, "Cannot create display locale registry");
  auto registry = std::make_shared<Registry>(raw, formatjs_display_registry_destroy);
  jsi::Object bridge(runtime);
  bridge.setProperty(runtime, "nativeLoad", hermes_bridge::load(runtime, "displayLoad",
      "Expected display locale JSON", "Rust display locale load failed", formatjs_display_registry_load, registry));
  bridge.setProperty(runtime, "nativeInfo", hermes_bridge::json<0, Bytes>(runtime, "displayInfo",
      nullptr, results, formatjs_display_registry_info, registry));
  bridge.setProperty(runtime, "nativeMatch", hermes_bridge::json<1, Bytes>(runtime, "displayMatch",
      "Expected display locale match JSON", results, formatjs_display_registry_match, registry));
  hermes_bridge::bind(runtime, bridge, "nativeCapture", "displayCapture", 2,
      [registry](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isBool())
          throw jsi::JSError(rt, "Expected display requested locales and lookup flag");
        auto list = args[0].asObject(rt).asArray(rt);
        const size_t length = list.size(rt);
        const bool lookup = args[1].getBool();
        FormatjsDisplaySnapshot *handle = nullptr;
        int32_t code = 0;
        if (length == 0) {
          code = formatjs_display_capture_typed(registry->get(), nullptr, 0, lookup, &handle);
        } else if (length == 1) {
          auto item = list.getValueAtIndex(rt, 0);
          if (!item.isString()) throw jsi::JSError(rt, "Expected display locale string");
          auto tag = item.asString(rt).utf8(rt);
          FormatjsDisplayLocaleSlice slice{hermes_bridge::bytesOf(tag), tag.size()};
          code = formatjs_display_capture_typed(registry->get(), &slice, 1, lookup, &handle);
        } else {
          std::vector<std::string> owned;
          std::vector<FormatjsDisplayLocaleSlice> slices;
          owned.reserve(length);
          slices.reserve(length);
          for (size_t i = 0; i < length; ++i) {
            auto item = list.getValueAtIndex(rt, i);
            if (!item.isString()) throw jsi::JSError(rt, "Expected display locale string");
            owned.push_back(item.asString(rt).utf8(rt));
          }
          for (const auto &tag : owned)
            slices.push_back(FormatjsDisplayLocaleSlice{hermes_bridge::bytesOf(tag), tag.size()});
          code = formatjs_display_capture_typed(registry->get(), slices.data(), slices.size(), lookup, &handle);
        }
        return hermes_bridge::created<Snapshot>(rt, code, handle, results.accepted, results.failure);
      });
  hermes_bridge::bind(runtime, bridge, "nativeCreate", "displayCreate", 5,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 5 || !args[0].isObject() || !args[1].isNumber() || !args[2].isNumber()
            || !args[3].isNumber() || !args[4].isNumber())
          throw jsi::JSError(rt, "Expected DisplayNames snapshot and typed options");
        auto snapshot = hermes_bridge::record<Snapshot>(
            rt, args[0], "Expected DisplayNames snapshot and typed options", "Invalid DisplayNames snapshot");
        FormatjsDisplayOptions options{
            static_cast<uint8_t>(args[1].asNumber()),
            static_cast<uint8_t>(args[2].asNumber()),
            static_cast<uint8_t>(args[3].asNumber()),
            static_cast<uint8_t>(args[4].asNumber()),
        };
        FormatjsDisplayHandle *handle = nullptr;
        auto code = formatjs_display_create_from_snapshot_typed(snapshot->handle.get(), &options, &handle);
        return hermes_bridge::created<Model>(rt, code, handle, 18, "Rust display construction failed");
      });
  hermes_bridge::bind(runtime, bridge, "nativeOf", "displayOf", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isString())
          throw jsi::JSError(rt, "Expected display record and code string");
        auto model = hermes_bridge::record<Model>(
            rt, args[0], "Expected display record and code string", "Invalid display record");
        auto units = args[1].asString(rt).utf16(rt);
        Bytes bytes;
        auto code = formatjs_display_of_utf16(
            model->handle.get(), reinterpret_cast<const uint16_t *>(units.data()), units.size(), &bytes.value);
        if (code == 0) return jsi::String::createFromUtf8(rt, bytes.value.data, bytes.value.len);
        if (code == 5) return jsi::Value::undefined();
        if (code == 1) return jsi::Value(1);
        throw jsi::JSError(rt, results.failure);
      });
  hermes_bridge::bind(runtime, bridge, "nativeQuery", "displayQuery", 2,
      [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
        if (count != 2 || !args[0].isObject() || !args[1].isString()) throw jsi::JSError(rt, "Expected display record and query JSON");
        auto model = hermes_bridge::record<Model>(rt, args[0], "Expected display record and query JSON", "Invalid display record");
        auto data = args[1].asString(rt).utf8(rt);
        Bytes bytes;
        auto code = formatjs_display_query(model->handle.get(), hermes_bridge::bytesOf(data), data.size(), &bytes.value);
        return hermes_bridge::result(rt, code, bytes, results.accepted, results.failure);
      });
  extensions.getPropertyAsFunction(runtime, "IntlDisplayNames").call(runtime, bridge);
}

void installDisplayNames(jsi::Runtime &runtime) {
  auto extensions = hermes_bridge::factory(runtime, wrapperSource, "formatjs:DisplayNames", "IntlDisplayNames");
  installDisplayNames(runtime, extensions);
}
} // namespace formatjs
