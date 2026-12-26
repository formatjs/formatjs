import com.ibm.icu.util.TimeZone;
import com.ibm.icu.util.TimeZone.SystemTimeZoneType;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;
import java.util.TreeSet;

/** Writes ICU's location zones for every well-formed region code, assigned or not. */
public final class LocaleTimeZoneOracle {
  public static void main(String[] args) throws Exception {
    try (PrintWriter out = new PrintWriter(args[0], StandardCharsets.UTF_8)) {
      for (char first = 'A'; first <= 'Z'; first++) {
        for (char second = 'A'; second <= 'Z'; second++) row(out, "" + first + second);
      }
      for (int code = 0; code < 1000; code++) row(out, String.format("%03d", code));
    }
  }

  private static void row(PrintWriter out, String region) {
    TreeSet<String> zones =
        new TreeSet<>(
            TimeZone.getAvailableIDs(SystemTimeZoneType.CANONICAL_LOCATION, region, null));
    out.println(region + "\t" + String.join(" ", zones));
  }
}
