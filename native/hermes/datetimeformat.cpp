#include <formatjs/hermes/bridge.h>
#include <formatjs/hermes/intl_datetimeformat.h>
#include <formatjs/intl/datetimeformat.h>
#include <formatjs/intl/datetimeformat_calendars.h>

#include <array>
#include <cstdint>
#include <cstring>
#include <exception>
#include <stdexcept>
#include <string>
#include <thread>
#include <type_traits>
#include <utility>
#include <vector>

namespace formatjs {
namespace jsi = facebook::jsi;
namespace {
constexpr char wrapperSource[] =
#include "datetimeformat.inc"
    ;
using Construction = std::unique_ptr<FormatjsDateTimeConstruction, decltype(&formatjs_datetime_construction_destroy)>;
using Formatter = std::unique_ptr<FormatjsDateTimeHandle, decltype(&formatjs_datetime_destroy)>;
using Registry = std::unique_ptr<FormatjsDateTimeRegistry, decltype(&formatjs_datetime_registry_destroy)>;
using Records = std::unique_ptr<FormatjsDateTimeRecords, decltype(&formatjs_datetime_records_destroy)>;
using Ticket = std::unique_ptr<FormatjsDateTimeTicket, decltype(&formatjs_datetime_ticket_destroy)>;
struct Record final : jsi::HostObject {
  Record(Ticket value, const void *owner, FormatjsDateTimeHandle *formatter = nullptr)
      : ticket(std::move(value)), owner(owner), formatter(formatter) {}
  Ticket ticket;
  const void *owner;
  FormatjsDateTimeHandle *formatter = nullptr;
  FormatjsDateTimeConstruction *construction = nullptr;
};
using Bytes = hermes_bridge::Buffer<FormatjsDateTimeBytes, formatjs_datetime_bytes_free>;
using hermes_bridge::bytesOf;
std::string stringArgument(jsi::Runtime &rt, const jsi::Value *args, size_t count, size_t index) {
  if (index >= count || !args[index].isString()) throw jsi::JSError(rt, "Expected DateTimeFormat string argument");
  return args[index].asString(rt).utf8(rt);
}
uint8_t byteArgument(jsi::Runtime &rt, const jsi::Value *args, size_t count, size_t index) {
  if (index >= count || !args[index].isNumber()) throw jsi::JSError(rt, "Expected DateTimeFormat numeric argument");
  double raw = args[index].asNumber();
  if (raw < 0 || raw > 255) throw jsi::JSError(rt, "DateTimeFormat numeric argument out of range");
  return static_cast<uint8_t>(raw);
}
struct LocalesBuffer {
  std::array<std::string, 4> inlineStrings;
  std::array<FormatjsDateTimeSlice, 4> inlineSlices;
  std::vector<std::string> heapStrings;
  std::vector<FormatjsDateTimeSlice> heapSlices;
  const FormatjsDateTimeSlice *data = nullptr;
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
constexpr const char *kPartTypes[] = {
    "literal",          "weekday",          "era",
    "year",             "month",            "day",
    "dayPeriod",        "hour",             "minute",
    "second",           "fractionalSecond", "timeZoneName",
    "relatedYear",      "yearName",         "unknown",
};
constexpr const char *kPartSources[] = {
    nullptr, "startRange", "shared", "endRange",
};
} // namespace

struct DateTimeFormatInstallation::State {
  explicit State(jsi::Runtime &rt) : runtime(rt), owner(std::this_thread::get_id()), registry(nullptr, formatjs_datetime_registry_destroy), records(nullptr, formatjs_datetime_records_destroy) {
    FormatjsDateTimeRegistry *raw = nullptr;
    if (formatjs_datetime_registry_create(&raw) != 0) throw std::runtime_error("Cannot create DateTimeFormat registry");
    registry.reset(raw);
    if (formatjs_datetime_calendar_load_compiled(registry.get()) != 0) throw std::runtime_error("Cannot load compiled DateTimeFormat calendars");
    FormatjsDateTimeRecords *handles = nullptr;
    if (formatjs_datetime_records_create(&handles) != 0) throw std::runtime_error("Cannot create DateTimeFormat records");
    records.reset(handles);
  }
  ~State() {
    requireOwner();
    records.reset();
    registry.reset();
  }
  void requireOwner() const {
    if (std::this_thread::get_id() != owner) std::terminate();
  }
  void drain() {
    requireOwner();
    if (formatjs_datetime_records_drain(records.get())) throw jsi::JSError(runtime, "Cannot drain DateTimeFormat records");
  }
  jsi::Object retainFormatter(FormatjsDateTimeTicket *rawTicket, FormatjsDateTimeHandle *rawHandle) {
    Ticket ticket(rawTicket, formatjs_datetime_ticket_destroy);
    return jsi::Object::createFromHostObject(
        runtime, std::make_shared<Record>(std::move(ticket), this, rawHandle));
  }
  template <typename T> jsi::Object retain(T value) {
    FormatjsDateTimeTicket *raw = nullptr;
    int32_t code;
    if constexpr (std::is_same_v<T, Construction>)
      code = formatjs_datetime_records_construction(records.get(), value.release(), &raw);
    else
      code = formatjs_datetime_records_formatter(records.get(), value.release(), &raw);
    Ticket ticket(raw, formatjs_datetime_ticket_destroy);
    if (code) throw jsi::JSError(runtime, "Cannot retain DateTimeFormat record");
    return jsi::Object::createFromHostObject(
        runtime, std::make_shared<Record>(std::move(ticket), this));
  }
  hermes_bridge::HostRef<Record> recordRef(const jsi::Value &value) {
    auto ref = hermes_bridge::recordRef<Record>(runtime, value, "Expected DateTimeFormat record", "Invalid DateTimeFormat record");
    if (ref->owner != this) throw jsi::JSError(runtime, "Invalid DateTimeFormat record");
    return ref;
  }
  template <typename T> typename T::element_type *getFrom(Record &model) {
    if constexpr (std::is_same_v<T, Construction>) {
      if (model.construction) return model.construction;
      FormatjsDateTimeConstruction *raw = nullptr;
      if (formatjs_datetime_records_get_construction(records.get(), model.ticket.get(), &raw) || !raw)
        throw jsi::JSError(runtime, "Invalid DateTimeFormat record");
      model.construction = raw;
      return raw;
    } else {
      if (model.formatter) return model.formatter;
      FormatjsDateTimeHandle *raw = nullptr;
      if (formatjs_datetime_records_get_formatter(records.get(), model.ticket.get(), &raw) || !raw)
        throw jsi::JSError(runtime, "Invalid DateTimeFormat record");
      model.formatter = raw;
      return raw;
    }
  }
  template <typename T> typename T::element_type *get(const jsi::Value &value) {
    auto model = recordRef(value);
    return getFrom<T>(*model.get());
  }
  void releaseConstruction(Record &model) {
    model.construction = nullptr;
    if (formatjs_datetime_records_release_construction(records.get(), model.ticket.get()))
      throw jsi::JSError(runtime, "Invalid DateTimeFormat record");
  }
  void releaseConstruction(const jsi::Value &value) {
    auto model = recordRef(value);
    releaseConstruction(*model.get());
  }
  jsi::Value status(int32_t code) {
    if (code == 0 || code == 1 || code == 4) return jsi::Value(code);
    if (code == 5 && !errors.empty() && errors.back()) {
      auto exception = std::exchange(errors.back(), nullptr);
      std::rethrow_exception(exception);
    }
    throw jsi::JSError(runtime, "Rust DateTimeFormat bridge failed: " + std::to_string(code));
  }
  jsi::Value result(int32_t code, const Bytes &bytes) {
    if (code != 0) return status(code);
    return jsi::String::createFromUtf8(runtime, bytes.value.data, bytes.value.len);
  }
  jsi::Value resultInline(int32_t code, const uint8_t *stackBuf, size_t stackCap, size_t outLen, const Bytes &overflow) {
    if (code != 0) return status(code);
    if (outLen <= stackCap) return jsi::String::createFromUtf8(runtime, stackBuf, outLen);
    return jsi::String::createFromUtf8(runtime, overflow.value.data, overflow.value.len);
  }
  jsi::Value decodeStrings(int32_t code, const Bytes &bytes) {
    if (code != 0) return status(code);
    const uint8_t *buf = bytes.value.data;
    size_t len = bytes.value.len;
    if (len < 4 || buf == nullptr) throw jsi::JSError(runtime, "Invalid packed DateTimeFormat strings payload");
    uint32_t count = 0;
    std::memcpy(&count, buf, 4);
    size_t pos = 4;
    jsi::Array out(runtime, count);
    for (uint32_t i = 0; i < count; ++i) {
      if (pos + 4 > len) throw jsi::JSError(runtime, "Truncated packed DateTimeFormat strings payload");
      uint32_t strLen = 0;
      std::memcpy(&strLen, buf + pos, 4);
      pos += 4;
      if (strLen > len - pos) throw jsi::JSError(runtime, "Truncated packed DateTimeFormat string entry");
      out.setValueAtIndex(runtime, i, jsi::String::createFromUtf8(runtime, buf + pos, strLen));
      pos += strLen;
    }
    return out;
  }
  jsi::Value decodeParts(int32_t code, const Bytes &bytes) {
    if (code != 0) return status(code);
    const uint8_t *buf = bytes.value.data;
    size_t len = bytes.value.len;
    if (len < 4 || buf == nullptr) throw jsi::JSError(runtime, "Invalid packed DateTimeFormat parts payload");
    uint32_t count = 0;
    std::memcpy(&count, buf, 4);
    size_t pos = 4;
    jsi::Array out(runtime, count);
    auto typeProp = jsi::PropNameID::forAscii(runtime, "type", 4);
    auto valueProp = jsi::PropNameID::forAscii(runtime, "value", 5);
    jsi::PropNameID sourceProp = jsi::PropNameID::forAscii(runtime, "source", 6);
    for (uint32_t i = 0; i < count; ++i) {
      if (pos + 6 > len) throw jsi::JSError(runtime, "Truncated packed DateTimeFormat parts payload");
      uint8_t kindId = buf[pos];
      uint8_t sourceId = buf[pos + 1];
      uint32_t valLen = 0;
      std::memcpy(&valLen, buf + pos + 2, 4);
      pos += 6;
      if (valLen > len - pos) throw jsi::JSError(runtime, "Truncated packed DateTimeFormat part value");
      const char *kindStr = kindId < std::size(kPartTypes) ? kPartTypes[kindId] : "unknown";
      jsi::Object part(runtime);
      part.setProperty(runtime, typeProp, jsi::String::createFromAscii(runtime, kindStr, std::strlen(kindStr)));
      part.setProperty(runtime, valueProp, jsi::String::createFromUtf8(runtime, buf + pos, valLen));
      if (sourceId != 0 && sourceId < std::size(kPartSources)) {
        const char *sourceStr = kPartSources[sourceId];
        part.setProperty(runtime, sourceProp, jsi::String::createFromAscii(runtime, sourceStr, std::strlen(sourceStr)));
      }
      pos += valLen;
      out.setValueAtIndex(runtime, i, std::move(part));
    }
    return out;
  }
  struct Callback {
    Callback(State &state, const jsi::Object &function) : state(state), function(state.runtime, function) {}
    State &state;
    jsi::WeakObject function;
    std::string response;
  };
  static int32_t calendar(void *context, int64_t milliseconds, FormatjsDateTimeBorrowed *out) noexcept {
    auto &callback = *static_cast<Callback *>(context);
    auto &state = callback.state;
    state.requireOwner();
    try {
      auto function = callback.function.lock(state.runtime);
      if (!function.isObject() || !function.asObject(state.runtime).isFunction(state.runtime))
        throw jsi::JSError(state.runtime, "DateTimeFormat calendar callback expired");
      auto response = function.asObject(state.runtime).asFunction(state.runtime).call(state.runtime, double(milliseconds));
      if (!response.isString()) throw jsi::JSError(state.runtime, "Expected calendar fields JSON");
      auto text = response.asString(state.runtime).utf8(state.runtime);
      callback.response = std::move(text);
      *out = {bytesOf(callback.response), callback.response.size()};
      return 0;
    } catch (...) {
      if (!state.errors.empty()) state.errors.back() = std::current_exception();
      return 1;
    }
  }
  static void releaseCalendar(void *context) noexcept { delete static_cast<Callback *>(context); }
  struct Frame {
    explicit Frame(State &state) : state(state), index(state.errors.size()) { state.errors.emplace_back(); }
    ~Frame() { state.errors.resize(index); }
    State &state;
    size_t index;
  };
  using Operation = jsi::Value (*)(State &, jsi::Runtime &, const jsi::Value *, size_t);
  static jsi::Function bind(jsi::Runtime &runtime, const char *name, size_t arity, const std::shared_ptr<State> &state, Operation operation, bool drainBefore = true) {
    return jsi::Function::createFromHostFunction(runtime, jsi::PropNameID::forAscii(runtime, name, std::strlen(name)), arity,
        [weak = std::weak_ptr<State>(state), operation, drainBefore](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
          auto state = weak.lock();
          if (!state) throw jsi::JSError(rt, "DateTimeFormat installation released");
          if (drainBefore) {
            state->drain();
          } else {
            state->requireOwner();
          }
          if (state->hasCustomCalendars) {
            Frame frame(*state);
            return operation(*state, rt, args, count);
          }
          return operation(*state, rt, args, count);
        });
  }
  jsi::Runtime &runtime;
  std::thread::id owner;
  Registry registry;
  Records records;
  std::vector<std::exception_ptr> errors;
  bool hasCustomCalendars = false;
};

DateTimeFormatInstallation::DateTimeFormatInstallation(std::shared_ptr<State> state) : state_(std::move(state)) {}
DateTimeFormatInstallation::~DateTimeFormatInstallation() { state_->requireOwner(); }
std::unique_ptr<DateTimeFormatInstallation> installDateTimeFormat(jsi::Runtime &runtime, jsi::Object &extensions) {
  using State = DateTimeFormatInstallation::State;
  auto state = std::make_shared<State>(runtime);
  jsi::Object bridge(runtime);
  bridge.setProperty(runtime, "fallbackSymbol", hermes_bridge::intlFallbackSymbol(runtime));
  auto add = [&](const char *name, size_t arity, State::Operation operation) {
    bridge.setProperty(runtime, name, State::bind(runtime, name, arity, state, operation, true));
  };
  auto addHot = [&](const char *name, size_t arity, State::Operation operation) {
    bridge.setProperty(runtime, name, State::bind(runtime, name, arity, state, operation, false));
  };
  add("nativeLoad", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2 || !args[0].isNumber()) throw jsi::JSError(rt, "Expected DateTimeFormat data kind");
    auto kind = args[0].asNumber();
    if (kind != 0 && kind != 1 && kind != 2) throw jsi::JSError(rt, "Invalid DateTimeFormat data kind");
    auto data = stringArgument(rt, args, count, 1);
    return state.status(formatjs_datetime_registry_load(state.registry.get(), uint32_t(kind), bytesOf(data), data.size()));
  });
  add("nativeInfo", 0, [](State &state, jsi::Runtime &, const jsi::Value *, size_t) -> jsi::Value {
    Bytes bytes;
    auto status = formatjs_datetime_registry_info(state.registry.get(), &bytes.value);
    return state.result(status, bytes);
  });
  add("nativeCalendars", 0, [](State &state, jsi::Runtime &, const jsi::Value *, size_t) -> jsi::Value {
    Bytes bytes;
    auto status = formatjs_datetime_registry_calendars(state.registry.get(), &bytes.value);
    return state.result(status, bytes);
  });
  add("nativeDefaultZone", 1, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    auto data = stringArgument(rt, args, count, 0);
    return state.status(formatjs_datetime_registry_zone(state.registry.get(), bytesOf(data), data.size()));
  });
  add("nativeHasZone", 1, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    auto name = stringArgument(rt, args, count, 0);
    auto status = formatjs_datetime_registry_has_zone(state.registry.get(), bytesOf(name), name.size());
    if (status == 0 || status == 1) return jsi::Value(status == 0);
    return state.status(status);
  });
  add("nativeLoadCalendar", 1, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    auto data = stringArgument(rt, args, count, 0);
    return state.status(formatjs_datetime_calendar_load(state.registry.get(), bytesOf(data), data.size()));
  });
  add("nativeCalendar", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    auto name = stringArgument(rt, args, count, 0);
    if (count != 2 || !args[1].isObject() || !args[1].asObject(rt).isFunction(rt)) throw jsi::JSError(rt, "Expected calendar callback");
    auto context = std::make_unique<State::Callback>(state, args[1].asObject(rt));
    auto raw = context.release();
    auto code = formatjs_datetime_registry_calendar(state.registry.get(), bytesOf(name), name.size(), raw, State::calendar, State::releaseCalendar);
    if (code == 0) state.hasCustomCalendars = true;
    return state.status(code);
  });
  add("nativeSupported", 1, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    auto data = stringArgument(rt, args, count, 0);
    Bytes bytes;
    auto status = formatjs_datetime_supported(state.registry.get(), bytesOf(data), data.size(), &bytes.value);
    return state.result(status, bytes);
  });
  add("nativeBegin", 0, [](State &state, jsi::Runtime &, const jsi::Value *, size_t) -> jsi::Value {
    FormatjsDateTimeConstruction *raw = nullptr;
    auto status = formatjs_datetime_begin(state.registry.get(), &raw);
    Construction handle(raw, formatjs_datetime_construction_destroy);
    if (status) return state.status(status);
    return state.retain(std::move(handle));
  });
  add("nativeResolve", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    auto data = stringArgument(rt, args, count, 1);
    return state.status(formatjs_datetime_resolve(state.get<Construction>(args[0]), bytesOf(data), data.size()));
  });
  add("nativeZone", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    auto data = stringArgument(rt, args, count, 1);
    return state.status(formatjs_datetime_zone(state.get<Construction>(args[0]), bytesOf(data), data.size()));
  });
  add("nativeCapture", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    auto data = stringArgument(rt, args, count, 1);
    return state.status(formatjs_datetime_capture(state.get<Construction>(args[0]), bytesOf(data), data.size()));
  });
  add("nativeCreate", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    auto data = stringArgument(rt, args, count, 1);
    FormatjsDateTimeHandle *raw = nullptr;
    auto status = formatjs_datetime_create(state.get<Construction>(args[0]), bytesOf(data), data.size(), &raw);
    Formatter handle(raw, formatjs_datetime_destroy);
    if (status) return state.status(status);
    return state.retain(std::move(handle));
  });
  add("nativeReleaseConstruction", 1, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 1) throw jsi::JSError(rt, "Expected construction record");
    state.releaseConstruction(args[0]);
    return jsi::Value::undefined();
  });
  add("nativeQuery", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    auto data = stringArgument(rt, args, count, 1);
    auto *handle = state.get<Formatter>(args[0]);
    Bytes bytes;
    auto status = formatjs_datetime_query(handle, bytesOf(data), data.size(), &bytes.value);
    return state.result(status, bytes);
  });
  addHot("nativeFormatNumber", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2 || !args[1].isNumber()) throw jsi::JSError(rt, "Expected DateTimeFormat record and number");
    auto *handle = state.get<Formatter>(args[0]);
    uint8_t stackBuf[256];
    size_t outLen = 0;
    Bytes overflow;
    auto status = formatjs_datetime_format_number_into(
        handle, args[1].asNumber(), stackBuf, sizeof(stackBuf), &outLen, &overflow.value);
    return state.resultInline(status, stackBuf, sizeof(stackBuf), outLen, overflow);
  });
  addHot("nativeCreateDefault", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2) throw jsi::JSError(rt, "Expected locales and dateLocale");
    LocalesBuffer locales;
    locales.extract(rt, args[0]);
    uint8_t dateLocale = byteArgument(rt, args, count, 1);
    FormatjsDateTimeTicket *rawTicket = nullptr;
    FormatjsDateTimeHandle *rawHandle = nullptr;
    auto status = formatjs_datetime_create_default_recorded(
        state.registry.get(), state.records.get(), locales.data, locales.len, 1, dateLocale,
        &rawTicket, &rawHandle);
    if (status) return state.status(status);
    return state.retainFormatter(rawTicket, rawHandle);
  });
  add("nativeBeginResolve", 6, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 6) throw jsi::JSError(rt, "Expected resolve arguments");
    LocalesBuffer locales;
    locales.extract(rt, args[0]);
    std::string calendarStr;
    if (args[2].isString()) calendarStr = args[2].asString(rt).utf8(rt);
    std::string numberingStr;
    if (args[3].isString()) numberingStr = args[3].asString(rt).utf8(rt);
    FormatjsDateTimeResolveOptions opts{};
    opts.locale_matcher = byteArgument(rt, args, count, 1);
    opts.hour12 = byteArgument(rt, args, count, 4);
    opts.hour_cycle = byteArgument(rt, args, count, 5);
    opts.already_canonical = 1;
    opts.calendar = {bytesOf(calendarStr), calendarStr.size()};
    opts.numbering_system = {bytesOf(numberingStr), numberingStr.size()};
    FormatjsDateTimeConstruction *raw = nullptr;
    auto status = formatjs_datetime_begin_resolve_typed(
        state.registry.get(), locales.data, locales.len, &opts, &raw);
    Construction handle(raw, formatjs_datetime_construction_destroy);
    if (status) return state.status(status);
    return state.retain(std::move(handle));
  });
  add("nativeZoneTyped", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2) throw jsi::JSError(rt, "Expected construction record and optional timeZone");
    auto *handle = state.get<Construction>(args[0]);
    if (args[1].isUndefined()) {
      return state.status(formatjs_datetime_zone_typed(handle, nullptr, 0, 0));
    }
    auto zone = stringArgument(rt, args, count, 1);
    return state.status(formatjs_datetime_zone_typed(handle, bytesOf(zone), zone.size(), 1));
  });
  add("nativeCaptureTyped", 12, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 12) throw jsi::JSError(rt, "Expected construction record and 11 component codes");
    auto *handle = state.get<Construction>(args[0]);
    FormatjsDateTimeComponents components{};
    components.weekday = byteArgument(rt, args, count, 1);
    components.era = byteArgument(rt, args, count, 2);
    components.year = byteArgument(rt, args, count, 3);
    components.month = byteArgument(rt, args, count, 4);
    components.day = byteArgument(rt, args, count, 5);
    components.day_period = byteArgument(rt, args, count, 6);
    components.hour = byteArgument(rt, args, count, 7);
    components.minute = byteArgument(rt, args, count, 8);
    components.second = byteArgument(rt, args, count, 9);
    components.fractional_second_digits = byteArgument(rt, args, count, 10);
    components.time_zone_name = byteArgument(rt, args, count, 11);
    return state.status(formatjs_datetime_capture_typed(handle, &components));
  });
  add("nativeCreateTyped", 6, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 6) throw jsi::JSError(rt, "Expected construction record and create options");
    auto model = state.recordRef(args[0]);
    auto *handle = state.getFrom<Construction>(*model.get());
    FormatjsDateTimeCreateOptions opts{};
    opts.format_matcher = byteArgument(rt, args, count, 1);
    opts.date_style = byteArgument(rt, args, count, 2);
    opts.time_style = byteArgument(rt, args, count, 3);
    opts.zoned_locale = byteArgument(rt, args, count, 4);
    opts.date_locale = byteArgument(rt, args, count, 5);
    FormatjsDateTimeHandle *raw = nullptr;
    auto status = formatjs_datetime_create_typed(handle, &opts, &raw);
    state.releaseConstruction(*model.get());
    Formatter formatter(raw, formatjs_datetime_destroy);
    if (status) return state.status(status);
    return state.retain(std::move(formatter));
  });
  add("nativeCaptureAndCreate", 17, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 17) throw jsi::JSError(rt, "Expected construction record, 11 component codes, and 5 create options");
    auto model = state.recordRef(args[0]);
    auto *handle = state.getFrom<Construction>(*model.get());
    FormatjsDateTimeComponents components{};
    components.weekday = byteArgument(rt, args, count, 1);
    components.era = byteArgument(rt, args, count, 2);
    components.year = byteArgument(rt, args, count, 3);
    components.month = byteArgument(rt, args, count, 4);
    components.day = byteArgument(rt, args, count, 5);
    components.day_period = byteArgument(rt, args, count, 6);
    components.hour = byteArgument(rt, args, count, 7);
    components.minute = byteArgument(rt, args, count, 8);
    components.second = byteArgument(rt, args, count, 9);
    components.fractional_second_digits = byteArgument(rt, args, count, 10);
    components.time_zone_name = byteArgument(rt, args, count, 11);
    auto captureStatus = formatjs_datetime_capture_typed(handle, &components);
    if (captureStatus) {
      state.releaseConstruction(*model.get());
      return state.status(captureStatus);
    }
    FormatjsDateTimeCreateOptions opts{};
    opts.format_matcher = byteArgument(rt, args, count, 12);
    opts.date_style = byteArgument(rt, args, count, 13);
    opts.time_style = byteArgument(rt, args, count, 14);
    opts.zoned_locale = byteArgument(rt, args, count, 15);
    opts.date_locale = byteArgument(rt, args, count, 16);
    FormatjsDateTimeHandle *raw = nullptr;
    auto status = formatjs_datetime_create_typed(handle, &opts, &raw);
    state.releaseConstruction(*model.get());
    Formatter formatter(raw, formatjs_datetime_destroy);
    if (status) return state.status(status);
    return state.retain(std::move(formatter));
  });
  addHot("nativeCreateTypedFull", 8, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 8 || !args[1].isNumber() || !args[5].isNumber() || !args[6].isNumber() || !args[7].isNumber())
      throw jsi::JSError(rt, "Expected full DateTimeFormat create arguments");
    LocalesBuffer locales;
    locales.extract(rt, args[0]);
    uint32_t resolvePacked = static_cast<uint32_t>(args[1].asNumber());
    std::string calendarStr;
    if (args[2].isString()) calendarStr = args[2].asString(rt).utf8(rt);
    std::string numberingStr;
    if (args[3].isString()) numberingStr = args[3].asString(rt).utf8(rt);
    FormatjsDateTimeResolveOptions resolveOpts{};
    resolveOpts.locale_matcher = static_cast<uint8_t>(resolvePacked & 0x3);
    resolveOpts.hour12 = static_cast<uint8_t>((resolvePacked >> 2) & 0x3);
    resolveOpts.hour_cycle = static_cast<uint8_t>((resolvePacked >> 4) & 0x7);
    resolveOpts.already_canonical = 1;
    resolveOpts.calendar = {bytesOf(calendarStr), calendarStr.size()};
    resolveOpts.numbering_system = {bytesOf(numberingStr), numberingStr.size()};
    std::string zoneStr;
    uint8_t hasZone = 0;
    if (!args[4].isUndefined()) {
      zoneStr = stringArgument(rt, args, count, 4);
      hasZone = 1;
    }
    uint32_t compLo = static_cast<uint32_t>(args[5].asNumber());
    uint32_t compHi = static_cast<uint32_t>(args[6].asNumber());
    FormatjsDateTimeComponents components{};
    components.weekday = static_cast<uint8_t>(compLo & 0xF);
    components.era = static_cast<uint8_t>((compLo >> 4) & 0xF);
    components.year = static_cast<uint8_t>((compLo >> 8) & 0xF);
    components.month = static_cast<uint8_t>((compLo >> 12) & 0xF);
    components.day = static_cast<uint8_t>((compLo >> 16) & 0xF);
    components.day_period = static_cast<uint8_t>((compLo >> 20) & 0xF);
    components.hour = static_cast<uint8_t>(compHi & 0xF);
    components.minute = static_cast<uint8_t>((compHi >> 4) & 0xF);
    components.second = static_cast<uint8_t>((compHi >> 8) & 0xF);
    components.fractional_second_digits = static_cast<uint8_t>((compHi >> 12) & 0xF);
    components.time_zone_name = static_cast<uint8_t>((compHi >> 16) & 0xF);
    uint32_t createPacked = static_cast<uint32_t>(args[7].asNumber());
    FormatjsDateTimeCreateOptions createOpts{};
    createOpts.format_matcher = static_cast<uint8_t>(createPacked & 0xF);
    createOpts.date_style = static_cast<uint8_t>((createPacked >> 4) & 0xF);
    createOpts.time_style = static_cast<uint8_t>((createPacked >> 8) & 0xF);
    createOpts.zoned_locale = static_cast<uint8_t>((createPacked >> 12) & 0xF);
    createOpts.date_locale = static_cast<uint8_t>((createPacked >> 16) & 0xF);
    FormatjsDateTimeTicket *rawTicket = nullptr;
    FormatjsDateTimeHandle *rawHandle = nullptr;
    auto createStatus = formatjs_datetime_create_full_recorded(
        state.registry.get(), state.records.get(), locales.data, locales.len, &resolveOpts,
        hasZone ? bytesOf(zoneStr) : nullptr, zoneStr.size(), hasZone, &components, &createOpts,
        &rawTicket, &rawHandle);
    if (createStatus) return state.status(createStatus);
    return state.retainFormatter(rawTicket, rawHandle);
  });
  bridge.setProperty(
      runtime, "nativeBindFormat",
      jsi::Function::createFromHostFunction(
          runtime, jsi::PropNameID::forAscii(runtime, "nativeBindFormat", 16), 1,
          [weak = std::weak_ptr<State>(state)](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *args, size_t count) -> jsi::Value {
            auto st = weak.lock();
            if (!st) throw jsi::JSError(rt, "DateTimeFormat installation released");
            st->requireOwner();
            if (count != 1) throw jsi::JSError(rt, "Expected DateTimeFormat record");
            auto model = st->recordRef(args[0]);
            auto *handle = st->getFrom<Formatter>(*model.get());
            return jsi::Function::createFromHostFunction(
                rt, jsi::PropNameID::forAscii(rt, "", 0), 1,
                [weak, owner = std::move(model.owner), handle](jsi::Runtime &callRt, const jsi::Value &, const jsi::Value *callArgs, size_t callCount) -> jsi::Value {
                  auto live = weak.lock();
                  if (!live) throw jsi::JSError(callRt, "DateTimeFormat installation released");
                  live->requireOwner();
                  if (callCount != 1 || !callArgs[0].isNumber())
                    throw jsi::JSError(callRt, "Expected numeric timestamp");
                  uint8_t stackBuf[256];
                  size_t outLen = 0;
                  Bytes overflow;
                  if (live->hasCustomCalendars) {
                    State::Frame frame(*live);
                    auto status = formatjs_datetime_format_number_into(
                        handle, callArgs[0].asNumber(), stackBuf, sizeof(stackBuf), &outLen, &overflow.value);
                    return live->resultInline(status, stackBuf, sizeof(stackBuf), outLen, overflow);
                  }
                  auto status = formatjs_datetime_format_number_into(
                      handle, callArgs[0].asNumber(), stackBuf, sizeof(stackBuf), &outLen, &overflow.value);
                  return live->resultInline(status, stackBuf, sizeof(stackBuf), outLen, overflow);
                });
          }));
  addHot("nativeFormatToPartsNumber", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2 || !args[1].isNumber()) throw jsi::JSError(rt, "Expected DateTimeFormat record and number");
    auto *handle = state.get<Formatter>(args[0]);
    Bytes bytes;
    auto status = formatjs_datetime_format_to_parts_number(handle, args[1].asNumber(), &bytes.value);
    return state.decodeParts(status, bytes);
  });
  addHot("nativeFormatRangeNumbers", 3, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 3 || !args[1].isNumber() || !args[2].isNumber())
      throw jsi::JSError(rt, "Expected DateTimeFormat record and two numbers");
    auto *handle = state.get<Formatter>(args[0]);
    uint8_t stackBuf[256];
    size_t outLen = 0;
    Bytes overflow;
    auto status = formatjs_datetime_format_range_numbers_into(
        handle, args[1].asNumber(), args[2].asNumber(), stackBuf, sizeof(stackBuf), &outLen, &overflow.value);
    return state.resultInline(status, stackBuf, sizeof(stackBuf), outLen, overflow);
  });
  addHot("nativeFormatRangeToPartsNumbers", 3, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 3 || !args[1].isNumber() || !args[2].isNumber())
      throw jsi::JSError(rt, "Expected DateTimeFormat record and two numbers");
    auto *handle = state.get<Formatter>(args[0]);
    Bytes bytes;
    auto status = formatjs_datetime_format_range_to_parts_numbers(handle, args[1].asNumber(), args[2].asNumber(), &bytes.value);
    return state.decodeParts(status, bytes);
  });
  addHot("nativeResolvedOptions", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2) throw jsi::JSError(rt, "Expected DateTimeFormat record and builder");
    auto *handle = state.get<Formatter>(args[0]);
    FormatjsDateTimeResolved resolved{};
    auto status = formatjs_datetime_resolved_typed(handle, &resolved);
    if (status != 0) return state.status(status);
    auto builder = args[1].asObject(rt).asFunction(rt);
    jsi::Value argv[19] = {
      jsi::String::createFromUtf8(rt, resolved.locale.data, resolved.locale.len),
      jsi::String::createFromUtf8(rt, resolved.calendar.data, resolved.calendar.len),
      jsi::String::createFromUtf8(rt, resolved.numbering_system.data, resolved.numbering_system.len),
      jsi::String::createFromUtf8(rt, resolved.time_zone.data, resolved.time_zone.len),
      jsi::Value(static_cast<int>(resolved.hour_cycle)),
      jsi::Value(static_cast<int>(resolved.hour12)),
      jsi::Value(static_cast<int>(resolved.components.weekday)),
      jsi::Value(static_cast<int>(resolved.components.era)),
      jsi::Value(static_cast<int>(resolved.components.year)),
      jsi::Value(static_cast<int>(resolved.components.month)),
      jsi::Value(static_cast<int>(resolved.components.day)),
      jsi::Value(static_cast<int>(resolved.components.day_period)),
      jsi::Value(static_cast<int>(resolved.components.hour)),
      jsi::Value(static_cast<int>(resolved.components.minute)),
      jsi::Value(static_cast<int>(resolved.components.second)),
      jsi::Value(static_cast<int>(resolved.components.fractional_second_digits)),
      jsi::Value(static_cast<int>(resolved.components.time_zone_name)),
      jsi::Value(static_cast<int>(resolved.date_style)),
      jsi::Value(static_cast<int>(resolved.time_style)),
    };
    return builder.call(rt, static_cast<const jsi::Value *>(argv), static_cast<size_t>(19));
  });
  add("nativeSupportedTyped", 2, [](State &state, jsi::Runtime &rt, const jsi::Value *args, size_t count) -> jsi::Value {
    if (count != 2 || !args[1].isBool()) throw jsi::JSError(rt, "Expected locales and lookup");
    LocalesBuffer locales;
    locales.extract(rt, args[0]);
    Bytes bytes;
    auto status = formatjs_datetime_supported_typed(state.registry.get(), locales.data, locales.len, args[1].getBool(), &bytes.value);
    return state.decodeStrings(status, bytes);
  });
  extensions.getPropertyAsFunction(runtime, "IntlDateTimeFormat").call(runtime, bridge);
  return std::unique_ptr<DateTimeFormatInstallation>(new DateTimeFormatInstallation(std::move(state)));
}
std::unique_ptr<DateTimeFormatInstallation> installDateTimeFormat(jsi::Runtime &runtime) {
  auto extensions = hermes_bridge::factory(runtime, wrapperSource, "formatjs:DateTimeFormat", "IntlDateTimeFormat");
  return installDateTimeFormat(runtime, extensions);
}
} // namespace formatjs
