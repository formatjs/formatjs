import com.ibm.icu.number.NumberFormatter;
import com.ibm.icu.util.ULocale;
import com.ibm.icu.util.VersionInfo;
import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

public class NumberSkeletonOracle {
    static void rows(List<String> rows, String locale, String skeleton, String... values) {
        var formatter = NumberFormatter.forSkeleton(skeleton).locale(ULocale.forLanguageTag(locale));
        for (String value : values)
            rows.add(String.join("\t", locale, skeleton, value, formatter.format(new BigDecimal(value)).toString()));
    }

    public static void main(String[] args) throws Exception {
        if (VersionInfo.ICU_VERSION.getMajor() != 79 || VersionInfo.ICU_VERSION.getMinor() != 1)
            throw new AssertionError("ICU4J 79.1 required");
        // ECMA-402 currencyDisplay has no value for unit-width-hidden, so that width is not compared.
        String[] widths = {
            "", " unit-width-short", " unit-width-iso-code", " unit-width-narrow", " unit-width-full-name"
        };
        // Without an explicit maximum, ICU keeps more fraction digits than ECMA-402. No value needs them.
        // ICU percent does not scale and ECMA-402 percent does, so only %x100 is compared.
        String[] skeletons = {
            "@@@*", "@@@+", "@*", "currency/USD @@@*",
            ".00*", ".00+", ".0*", "currency/EUR .0*",
            "%x100", "%x100 .00", "%x100 .00*", "%x100 @@@*",
            "measure-unit/length-meter per-measure-unit/duration-second",
            "per-measure-unit/duration-second measure-unit/length-meter",
            "measure-unit/length-kilometer per-measure-unit/duration-hour unit-width-full-name",
            "measure-unit/length-kilometer per-measure-unit/duration-hour unit-width-narrow",
            "measure-unit/volume-liter per-measure-unit/length-kilometer",
            "measure-unit/digital-megabyte per-measure-unit/duration-second",
            "measure-unit/digital-megabyte per-measure-unit/duration-second unit-width-full-name",
            "measure-unit/length-meter per-measure-unit/duration-second .00*"
        };
        // ICU rounds ties to even and ECMA-402 rounds them away from zero, so no value is a tie.
        List<String> rows = new ArrayList<>();
        rows.add("locale\tskeleton\tvalue\texpected");
        for (String locale : new String[]{"en", "de", "fr", "ja", "ru", "sv", "zh"}) {
            for (String currency : new String[]{"USD", "CAD", "EUR", "GBP", "JPY", "SEK"})
                for (String width : widths)
                    rows(rows, locale, "currency/" + currency + width, "1", "2", "-5", "1234.56");
            for (String skeleton : skeletons)
                rows(rows, locale, skeleton, "0", "0.25", "1", "2", "-5", "12", "1234.56");
        }
        Files.write(Path.of(args[0]), rows, StandardCharsets.UTF_8);
        System.out.println(rows.size() - 1 + " ICU4J number skeleton fixtures");
    }
}
