#include <unicode/ucal.h>
#include <unicode/uloc.h>
#include <unicode/uvernum.h>

#include <cstdlib>
#include <fstream>
#include <iostream>
#include <string>

static_assert(U_ICU_VERSION_MAJOR_NUM == 79 && U_ICU_VERSION_MINOR_NUM == 1);

static std::string weekInfo(const std::string &tag) {
  char locale[ULOC_FULLNAME_CAPACITY];
  UErrorCode status = U_ZERO_ERROR;
  uloc_forLanguageTag(tag.c_str(), locale, sizeof locale, nullptr, &status);
  UCalendar *calendar = ucal_open(nullptr, 0, locale, UCAL_DEFAULT, &status);
  if (U_FAILURE(status)) return u_errorName(status);
  // ICU numbers Sunday 1; ISO 8601 numbers Monday 1 and Sunday 7.
  const int firstDay = (ucal_getAttribute(calendar, UCAL_FIRST_DAY_OF_WEEK) + 5) % 7 + 1;
  std::string result = std::to_string(firstDay) + '\t';
  for (int day = 1; day <= 7; day++) {
    const auto weekday = static_cast<UCalendarDaysOfWeek>(day % 7 + 1);
    if (ucal_getDayOfWeekType(calendar, weekday, &status) != UCAL_WEEKDAY)
      result += std::to_string(day);
  }
  ucal_close(calendar);
  return U_FAILURE(status) ? u_errorName(status) : result;
}

// Checks the ICU4J week fixtures against ICU4C.
int main() {
  const char *path = std::getenv("LOCALE_WEEK_INFO_FIXTURES");
  std::ifstream input(path ? path : "");
  int checked = 0, failures = 0;
  for (std::string row; std::getline(input, row); checked++) {
    const auto tab = row.find('\t');
    const std::string tag = row.substr(0, tab);
    const std::string expected = tab == std::string::npos ? "" : row.substr(tab + 1);
    const std::string actual = weekInfo(tag);
    if (actual != expected) {
      std::cerr << tag << ": ICU4J " << expected << ", ICU4C " << actual << '\n';
      failures++;
    }
  }
  std::cout << "Checked " << checked << " locales\n";
  return checked > 9000 && !failures ? 0 : 1;
}
