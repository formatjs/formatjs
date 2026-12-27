#include <unicode/uchar.h>
#include <unicode/uloc.h>
#include <unicode/unistr.h>
#include <unicode/uscript.h>
#include <unicode/uvernum.h>

#include <cstdlib>
#include <fstream>
#include <iostream>
#include <string>

static_assert(U_ICU_VERSION_MAJOR_NUM == 79 && U_ICU_VERSION_MINOR_NUM == 1);

static std::string scriptDirection(const std::string &code) {
  const auto script =
      static_cast<UScriptCode>(u_getPropertyValueEnum(UCHAR_SCRIPT, code.c_str()));
  if (script < 0) return "missing";
  const icu::UnicodeString sample = uscript_getSampleUnicodeString(script);
  const bool rtl = uscript_isRightToLeft(script);
  const auto bidi = sample.isEmpty() ? U_OTHER_NEUTRAL : u_charDirection(sample.char32At(0));
  if (rtl) return bidi == U_RIGHT_TO_LEFT || bidi == U_RIGHT_TO_LEFT_ARABIC ? "rtl" : "conflict";
  return bidi == U_LEFT_TO_RIGHT ? "ltr" : "none";
}

static std::string localeDirection(const std::string &tag) {
  char locale[ULOC_FULLNAME_CAPACITY];
  UErrorCode status = U_ZERO_ERROR;
  uloc_forLanguageTag(tag.c_str(), locale, sizeof locale, nullptr, &status);
  const bool rtl = uloc_isRightToLeft(locale);
  const auto layout = uloc_getCharacterOrientation(locale, &status);
  if (U_FAILURE(status)) return u_errorName(status);
  if (layout != (rtl ? ULOC_LAYOUT_RTL : ULOC_LAYOUT_LTR)) return "conflict";
  return rtl ? "rtl" : "ltr";
}

// Checks the ICU4J direction fixtures against ICU4C.
int main() {
  const char *path = std::getenv("LOCALE_TEXT_INFO_FIXTURES");
  std::ifstream input(path ? path : "");
  int scripts = 0, locales = 0, failures = 0;
  std::string kind, code, expected;
  while (input >> kind >> code >> expected) {
    const bool script = kind == "script";
    (script ? scripts : locales)++;
    const std::string actual = script ? scriptDirection(code) : localeDirection(code);
    if (actual != expected) {
      std::cerr << code << ": ICU4J " << expected << ", ICU4C " << actual << '\n';
      failures++;
    }
  }
  std::cout << "Checked " << scripts << " scripts and " << locales << " locales\n";
  return scripts == u_getIntPropertyMaxValue(UCHAR_SCRIPT) + 1 && locales > 700 && !failures ? 0
                                                                                            : 1;
}
