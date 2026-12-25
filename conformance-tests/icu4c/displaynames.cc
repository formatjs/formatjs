#include <unicode/ucurr.h>
#include <unicode/udatpg.h>
#include <unicode/uldnames.h>
#include <unicode/uloc.h>
#include <unicode/unistr.h>
#include <unicode/uvernum.h>

#include <fstream>
#include <iostream>
#include <memory>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

using Codes = std::vector<std::pair<const char*, const char*>>;

int main(int argc, char** argv) {
  static_assert(U_ICU_VERSION_MAJOR_NUM == 79 && U_ICU_VERSION_MINOR_NUM == 1);
  if (argc != 2) throw std::runtime_error("Expected an output path");
  std::ofstream output(argv[1]);

  const std::vector<std::string> languages = {
      "az", "en-GB", "en-US", "ug", "zh-Hant", "de-AT", "de-US", "es-419", "sr-Latn-RS",
      "de-1901", "de-CH-1901", "en-scotland"};
  const std::vector<std::string> regions = {"US", "GB", "HK", "MO", "PS", "BA", "FR", "JP", "419", "001"};
  const std::vector<std::string> scripts = {"Latn", "Cyrl", "Arab", "Hans", "Hant", "Jpan"};
  const std::vector<std::string> currencies = {"USD", "EUR", "GBP", "JPY", "SEK"};
  // ICU resources use the CLDR calendar keys. ECMA-402 uses BCP 47 types.
  const Codes calendars = {
      {"gregory", "gregorian"}, {"buddhist", "buddhist"},           {"japanese", "japanese"},
      {"chinese", "chinese"},   {"ethioaa", "ethiopic-amete-alem"}, {"islamic-civil", "islamic-civil"}};
  const std::vector<std::pair<const char*, UDateTimePatternField>> fields = {
      {"era", UDATPG_ERA_FIELD},         {"year", UDATPG_YEAR_FIELD},
      {"quarter", UDATPG_QUARTER_FIELD}, {"month", UDATPG_MONTH_FIELD},
      {"weekOfYear", UDATPG_WEEK_OF_YEAR_FIELD}, {"weekday", UDATPG_WEEKDAY_FIELD},
      {"day", UDATPG_DAY_FIELD},         {"dayPeriod", UDATPG_DAYPERIOD_FIELD},
      {"hour", UDATPG_HOUR_FIELD},       {"minute", UDATPG_MINUTE_FIELD},
      {"second", UDATPG_SECOND_FIELD},   {"timeZoneName", UDATPG_ZONE_FIELD}};
  const std::vector<std::pair<const char*, UDateTimePGDisplayWidth>> styles = {
      {"long", UDATPG_WIDE}, {"short", UDATPG_ABBREVIATED}, {"narrow", UDATPG_NARROW}};

  const std::vector<std::pair<const char*, UDisplayContext>> languageDisplays = {
      {"dialect", UDISPCTX_DIALECT_NAMES}, {"standard", UDISPCTX_STANDARD_NAMES}};

  output << "type\tstyle\tlanguageDisplay\tlocale\tcode\texpected\n";
  int count = 0;
  for (const char* locale : {"en", "de", "fr", "es", "ru", "ja", "ko", "ar", "zh"}) {
    UErrorCode status = U_ZERO_ERROR;
    std::unique_ptr<UDateTimePatternGenerator, decltype(&udatpg_close)> generator(
        udatpg_open(locale, &status), udatpg_close);
    if (U_FAILURE(status)) throw std::runtime_error("ICU4C pattern generator setup failed");
    for (const auto& [style, width] : styles) {
      // LocaleDisplayNames has no narrow length, so narrow expects ICU's short name.
      UDisplayContext contexts[] = {
          width == UDATPG_WIDE ? UDISPCTX_LENGTH_FULL : UDISPCTX_LENGTH_SHORT,
          UDISPCTX_DIALECT_NAMES, UDISPCTX_NO_SUBSTITUTE};
      std::unique_ptr<ULocaleDisplayNames, decltype(&uldn_close)> names(
          uldn_openForContext(locale, contexts, 3, &status), uldn_close);
      if (U_FAILURE(status)) throw std::runtime_error("ICU4C DisplayNames setup failed");
      UChar buffer[1024];
      auto write = [&, style = style](const char* type, const std::string& code, const UChar* name, int32_t length,
                                      const char* languageDisplay = "") {
        if (U_FAILURE(status) || length <= 0)
          throw std::runtime_error(std::string("Missing ICU4C name: ") + locale + '/' + type + '/' + code);
        std::string text;
        icu::UnicodeString(name, length).toUTF8String(text);
        output << type << '\t' << style << '\t' << languageDisplay << '\t' << locale << '\t' << code << '\t' << text << '\n';
        count++;
      };
      for (const auto& [display, context] : languageDisplays) {
        contexts[1] = context;
        std::unique_ptr<ULocaleDisplayNames, decltype(&uldn_close)> languageNames(
            uldn_openForContext(locale, contexts, 3, &status), uldn_close);
        if (U_FAILURE(status)) throw std::runtime_error("ICU4C DisplayNames setup failed");
        for (const auto& code : languages) {
          // uldn_localeDisplayName needs an ICU locale ID to recognize variants.
          char id[ULOC_FULLNAME_CAPACITY];
          uloc_forLanguageTag(code.c_str(), id, sizeof(id), nullptr, &status);
          write("language", code, buffer, uldn_localeDisplayName(languageNames.get(), id, buffer, 1024, &status), display);
        }
      }
      for (const auto& code : regions)
        write("region", code, buffer, uldn_regionDisplayName(names.get(), code.c_str(), buffer, 1024, &status));
      for (const auto& code : scripts)
        write("script", code, buffer, uldn_scriptDisplayName(names.get(), code.c_str(), buffer, 1024, &status));
      for (const auto& [code, key] : calendars)
        write("calendar", code, buffer, uldn_keyValueDisplayName(names.get(), "calendar", key, buffer, 1024, &status));
      // CLDR has one display name per currency. Its short and narrow data are symbols.
      for (const auto& code : currencies) {
        int32_t length = 0;
        icu::UnicodeString currency = icu::UnicodeString::fromUTF8(code);
        const UChar* name = ucurr_getName(currency.getTerminatedBuffer(), locale, UCURR_LONG_NAME, nullptr, &length, &status);
        write("currency", code, name, length);
      }
      for (const auto& [code, field] : fields)
        write("dateTimeField", code, buffer, udatpg_getFieldDisplayName(generator.get(), field, width, buffer, 1024, &status));
    }
  }
  output.close();
  if (!output) throw std::runtime_error("Cannot write DisplayNames fixtures");
  std::cout << count << " ICU4C display-name fixtures\n";
}
