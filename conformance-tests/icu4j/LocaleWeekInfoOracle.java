import com.ibm.icu.util.Calendar;
import com.ibm.icu.util.ULocale;
import com.ibm.icu.util.VersionInfo;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.util.LinkedHashSet;
import java.util.Locale;
import java.util.Set;

/** Writes ICU's first weekday and weekend, as ISO weekdays, for region and keyword combinations. */
public final class LocaleWeekInfoOracle {
  private static final String[] LOCALES = {
    "und", "zxx", "en", "en-US", "en-AU", "ar-EG", "fa-AF", "hi-IN"
  };
  private static final String[] CALENDARS = {"", "-ca-gregory", "-ca-iso8601", "-ca-islamic-civil"};
  private static final String[] FIRST_DAYS = {
    "", "-fw-mon", "-fw-tue", "-fw-wed", "-fw-thu", "-fw-fri", "-fw-sat", "-fw-sun", "-fw-xyz"
  };
  private static final String[] OVERRIDES = {"", "-rg-afzzzz", "-rg-uszzzz", "-rg-usca", "-rg-qqzzzz"};
  private static final String[] SUBDIVISIONS = {"", "-sd-afkab", "-sd-gbsct", "-sd-usca"};

  public static void main(String[] args) throws Exception {
    if (VersionInfo.ICU_VERSION.getMajor() != 79 || VersionInfo.ICU_VERSION.getMinor() != 1)
      throw new AssertionError("ICU4J 79.1 required");
    Set<String> tags = new LinkedHashSet<>();
    for (char first = 'A'; first <= 'Z'; first++) {
      for (char second = 'A'; second <= 'Z'; second++) addRegion(tags, "" + first + second);
    }
    for (String code : new String[] {"001", "419", "840"}) addRegion(tags, code);
    for (String locale : LOCALES)
      for (String calendar : CALENDARS)
        for (String firstDay : FIRST_DAYS)
          for (String override : OVERRIDES)
            for (String subdivision : SUBDIVISIONS) {
              String keywords = calendar + firstDay + override + subdivision;
              tags.add(keywords.isEmpty() ? locale : locale + "-u" + keywords);
            }
    try (PrintWriter out = new PrintWriter(args[0], StandardCharsets.UTF_8)) {
      for (String tag : tags) out.println(tag + "\t" + weekInfo(tag));
    }
  }

  /** The two overridden locales differ, so a region that changes neither has no ICU week data. */
  private static void addRegion(Set<String> tags, String region) {
    tags.add("und-" + region);
    tags.add("und-" + region + "-u-ca-iso8601");
    String override = "-rg-" + region.toLowerCase(Locale.ROOT) + "zzzz";
    for (String locale : new String[] {"en-US", "ar-EG"}) {
      tags.add(locale + "-u" + override);
      tags.add(locale + "-u-ca-iso8601" + override);
    }
  }

  private static String weekInfo(String tag) {
    Calendar calendar = Calendar.getInstance(ULocale.forLanguageTag(tag));
    StringBuilder weekend = new StringBuilder();
    for (int day = 1; day <= 7; day++) {
      // ICU numbers Sunday 1; ISO 8601 numbers Monday 1 and Sunday 7.
      if (calendar.getDayOfWeekType(day % 7 + 1) != Calendar.WEEKDAY) weekend.append(day);
    }
    int firstDay = (calendar.getFirstDayOfWeek() + 5) % 7 + 1;
    return firstDay + "\t" + weekend;
  }
}
