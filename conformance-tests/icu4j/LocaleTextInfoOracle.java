import com.ibm.icu.lang.UCharacter;
import com.ibm.icu.lang.UCharacterDirection;
import com.ibm.icu.lang.UProperty;
import com.ibm.icu.lang.UScript;
import com.ibm.icu.util.ULocale;
import com.ibm.icu.util.VersionInfo;
import java.io.PrintWriter;
import java.nio.charset.StandardCharsets;

/** Writes ICU's direction for every script code and every available locale. */
public final class LocaleTextInfoOracle {
  public static void main(String[] args) throws Exception {
    if (VersionInfo.ICU_VERSION.getMajor() != 79 || VersionInfo.ICU_VERSION.getMinor() != 1)
      throw new AssertionError("ICU4J 79.1 required");
    try (PrintWriter out = new PrintWriter(args[0], StandardCharsets.UTF_8)) {
      for (int script = 0; script <= UCharacter.getIntPropertyMaxValue(UProperty.SCRIPT); script++)
        out.println("script\t" + UScript.getShortName(script) + "\t" + direction(script));
      for (ULocale locale : ULocale.getAvailableLocales()) {
        String direction = locale.isRightToLeft() ? "rtl" : "ltr";
        if (!locale.getCharacterOrientation().equals(
            direction.equals("rtl") ? "right-to-left" : "left-to-right"))
          throw new AssertionError("Script and layout directions differ: " + locale);
        out.println("locale\t" + locale.toLanguageTag() + "\t" + direction);
      }
    }
  }

  /** isRightToLeft is false for scripts without data, so require a directional sample. */
  private static String direction(int script) {
    String sample = UScript.getSampleString(script);
    boolean rtl = UScript.isRightToLeft(script);
    if (!sample.isEmpty()) {
      int bidi = UCharacter.getDirection(sample.codePointAt(0));
      if (rtl
          && (bidi == UCharacterDirection.RIGHT_TO_LEFT
              || bidi == UCharacterDirection.RIGHT_TO_LEFT_ARABIC)) return "rtl";
      if (!rtl && bidi == UCharacterDirection.LEFT_TO_RIGHT) return "ltr";
    }
    if (rtl) throw new AssertionError("Unexpected sample for " + UScript.getShortName(script));
    return "none";
  }
}
