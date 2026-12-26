#include <unicode/strenum.h>
#include <unicode/timezone.h>

#include <cstdlib>
#include <fstream>
#include <iostream>
#include <memory>
#include <set>
#include <string>

// Checks the ICU4J region fixtures against ICU4C.
int main() {
  const char *path = std::getenv("LOCALE_TIME_ZONE_FIXTURES");
  std::ifstream input(path ? path : "");
  if (!input) {
    std::cerr << "Cannot read LOCALE_TIME_ZONE_FIXTURES\n";
    return 1;
  }
  size_t checked = 0, failures = 0;
  for (std::string row; std::getline(input, row); checked++) {
    const auto tab = row.find('\t');
    if (tab == std::string::npos) {
      std::cerr << "Malformed row: " << row << '\n';
      return 1;
    }
    const std::string region = row.substr(0, tab);
    UErrorCode status = U_ZERO_ERROR;
    std::unique_ptr<icu::StringEnumeration> zones(icu::TimeZone::createTimeZoneIDEnumeration(
        UCAL_ZONE_TYPE_CANONICAL_LOCATION, region.c_str(), nullptr, status));
    std::set<std::string> sorted;
    if (U_SUCCESS(status)) {
      while (const char *zone = zones->next(nullptr, status)) sorted.insert(zone);
    }
    std::string actual;
    for (const auto &zone : sorted) actual += (actual.empty() ? "" : " ") + zone;
    if (U_FAILURE(status) || actual != row.substr(tab + 1)) {
      std::cerr << region << ": ICU4J [" << row.substr(tab + 1) << "], ICU4C [" << actual << "] "
                << u_errorName(status) << '\n';
      failures++;
    }
  }
  std::cout << "Checked " << checked << " regions\n";
  return checked == 26 * 26 + 1000 && failures == 0 ? 0 : 1;
}
