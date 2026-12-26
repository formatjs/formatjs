#include <unicode/fmtable.h>
#include <unicode/numberformatter.h>
#include <unicode/numberrangeformatter.h>
#include <unicode/plurrule.h>
#include <unicode/uvernum.h>

#include <cstdlib>
#include <fstream>
#include <iostream>
#include <memory>
#include <sstream>
#include <string>
#include <vector>

static std::string utf8(const icu::UnicodeString &value) {
  std::string result;
  value.toUTF8String(result);
  return result;
}

static icu::Formattable decimalFormattable(const std::string &text, UErrorCode &status) {
  icu::Formattable result;
  result.setDecimalNumber(icu::StringPiece(text), status);
  return result;
}

static bool checkCompactPlurals(const char *path) {
  if (!path) return false;
  std::ifstream input(path);
  if (!input) return false;
  std::string row;
  std::getline(input, row);

  size_t checked = 0;
  std::string curLocaleTag;
  std::string curType;
  std::string curSkeleton;
  icu::Locale curLocale;
  std::unique_ptr<icu::PluralRules> curRules;
  icu::number::LocalizedNumberFormatter curFormatter;

  while (std::getline(input, row)) {
    std::istringstream fields(row);
    std::vector<std::string> v;
    for (std::string value; std::getline(fields, value, '\t');) v.push_back(value);
    if (v.size() != 6) return false;

    UErrorCode status = U_ZERO_ERROR;
    if (v[0] != curLocaleTag) {
      curLocaleTag = v[0];
      curLocale = icu::Locale::forLanguageTag(curLocaleTag, status);
      curType.clear();
      curSkeleton.clear();
      if (U_FAILURE(status)) return false;
    }
    if (v[1] != curType) {
      curType = v[1];
      auto type = curType == "cardinal" ? UPLURAL_TYPE_CARDINAL : UPLURAL_TYPE_ORDINAL;
      curRules.reset(icu::PluralRules::forLocale(curLocale, type, status));
      if (U_FAILURE(status) || !curRules) return false;
    }
    if (v[3] != curSkeleton) {
      curSkeleton = v[3];
      curFormatter = icu::number::NumberFormatter::forSkeleton(
                         icu::UnicodeString::fromUTF8(curSkeleton), status)
                         .locale(curLocale);
      if (U_FAILURE(status)) return false;
    }

    auto formatted = curFormatter.formatDecimal(icu::StringPiece(v[4]), status);
    std::string actual = utf8(curRules->select(formatted, status));
    if (U_FAILURE(status) || actual != v[5]) {
      std::cerr << "ICU4C/ICU4J compact plural mismatch: " << row
                << " (icu4c=" << actual << ")\n";
      return false;
    }
    ++checked;
  }
  std::cout << checked << " ICU4C 79 compact plural checks passed\n";
  return checked == 77400;
}

static bool checkCompactRanges(const char *path) {
  if (!path) return false;
  std::ifstream input(path);
  if (!input) return false;
  std::string row;
  std::getline(input, row);

  size_t checked = 0;
  std::string curLocaleTag;
  std::string curSkeleton;
  icu::Locale curLocale;
  std::unique_ptr<icu::PluralRules> curRules;
  icu::number::LocalizedNumberRangeFormatter curRangeFormatter;

  while (std::getline(input, row)) {
    std::istringstream fields(row);
    std::vector<std::string> v;
    for (std::string value; std::getline(fields, value, '\t');) v.push_back(value);
    if (v.size() != 9) return false;

    UErrorCode status = U_ZERO_ERROR;
    if (v[0] != curLocaleTag) {
      curLocaleTag = v[0];
      curLocale = icu::Locale::forLanguageTag(curLocaleTag, status);
      curRules.reset(icu::PluralRules::forLocale(curLocale, UPLURAL_TYPE_CARDINAL, status));
      curSkeleton.clear();
      if (U_FAILURE(status) || !curRules) return false;
    }
    if (v[2] != curSkeleton) {
      curSkeleton = v[2];
      auto base = icu::number::NumberFormatter::forSkeleton(
          icu::UnicodeString::fromUTF8(curSkeleton), status);
      curRangeFormatter = icu::number::NumberRangeFormatter::withLocale(curLocale)
                              .numberFormatterBoth(base)
                              .identityFallback(UNUM_IDENTITY_FALLBACK_SINGLE_VALUE);
      if (U_FAILURE(status)) return false;
    }

    auto start = decimalFormattable(v[3], status);
    auto end = decimalFormattable(v[4], status);
    auto formatted = curRangeFormatter.formatFormattableRange(start, end, status);
    std::string actual = utf8(curRules->select(formatted, status));
    if (U_FAILURE(status) || actual != v[7]) {
      std::cerr << "ICU4C/ICU4J compact plural range mismatch: " << row
                << " (icu4c=" << actual << ")\n";
      return false;
    }
    ++checked;
  }
  std::cout << checked << " ICU4C 79 compact plural range checks passed\n";
  return checked == 1584;
}

int main() {
  static_assert(U_ICU_VERSION_MAJOR_NUM == 79);
  return checkCompactPlurals(std::getenv("PLURAL_RULES_COMPACT_FIXTURES")) &&
                 checkCompactRanges(std::getenv("PLURAL_RULES_COMPACT_RANGE_FIXTURES"))
             ? 0
             : 1;
}
