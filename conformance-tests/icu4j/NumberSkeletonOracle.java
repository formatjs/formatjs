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
        for (String value : values) {
            // BigDecimal drops negative zero, so format "-0.0" as IEEE-754 double to preserve -0.
            var formatted = value.equals("-0.0")
                ? formatter.format(Double.parseDouble(value))
                : formatter.format(new BigDecimal(value));
            rows.add(String.join("\t", locale, skeleton, value, formatted.toString()));
        }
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
            "@@@*", "@*", "currency/USD @@@*",
            ".00*", ".0*", "currency/EUR .0*",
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
        String[] groupingSkeletons = {
            "group-off", ",_", "group-min2", ",?", "group-auto", "group-on-aligned", ",!"
        };
        String[] signNegativeSkeletons = {
            "sign-negative", "+-", "sign-negative .", "+- .",
            "currency/USD sign-accounting-negative", "currency/USD ()-",
            "currency/USD sign-accounting-negative .", "currency/USD ()- ."
        };
        String[] numberingSystemSkeletons = {
            "latin", "numbering-system/latn", "numbering-system/arabext"
        };
        String[] precisionIncrementSkeletons = {
            "precision-increment/0.05",
            "precision-increment/0.50",
            "precision-increment/5",
            "precision-increment/0.25",
            "precision-increment/0.01",
            "precision-increment/5.00",
            "precision-increment/0.05/w"
        };
        String[] trailingZeroSkeletons = {
            "precision-integer/w",
            "./w",
            "@@/w",
            "@@*/w",
            "@@##/w",
            ".00/@@r/w",
            ".00/@@s/w",
            "currency/USD precision-currency-standard/w",
            "precision-unlimited/w",
            ".*/w"
        };
        String[] precisionSkeletons = {
            "base-unit .00",
            "precision-unlimited",
            ".*",
            "currency/USD precision-unlimited",
            "currency/USD .*",
            "currency/USD precision-currency-standard",
            "currency/JPY precision-currency-standard"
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
        // es has minimumGroupingDigits = 2, distinguishing group-auto/group-min2 from group-on-aligned.
        for (String locale : new String[]{"en", "de", "es", "fr"}) {
            for (String skeleton : groupingSkeletons)
                rows(rows, locale, skeleton, "0", "123", "1234", "12345", "-1234", "1234567.89");
        }
        for (String locale : new String[]{"en", "de", "fr", "ja"}) {
            for (String skeleton : signNegativeSkeletons)
                rows(rows, locale, skeleton, "-0.0", "-0.2", "0", "1", "-1", "-5");
            for (String skeleton : precisionIncrementSkeletons)
                rows(rows, locale, skeleton, "0", "1", "1.23", "1.28", "12.34", "12.76", "-1.23", "-1.28", "1234.56");
            for (String skeleton : trailingZeroSkeletons)
                rows(rows, locale, skeleton, "0", "1", "1.2", "1.23", "1.234", "12", "12.34", "-5");
            rows(rows, locale, "base-unit", "0", "1", "1.2", "1.23", "12.34", "-5");
            for (String skeleton : precisionSkeletons)
                rows(rows, locale, skeleton, "0", "1", "1.2", "1.23456", "12.3456", "-5");
        }
        // fa defaults to arabext digits, verifying latin and numbering-system overrides.
        for (String locale : new String[]{"en", "fa"}) {
            for (String skeleton : numberingSystemSkeletons)
                rows(rows, locale, skeleton, "0", "1234.56", "-5");
        }
        Files.write(Path.of(args[0]), rows, StandardCharsets.UTF_8);
        System.out.println(rows.size() - 1 + " ICU4J number skeleton fixtures");
    }
}
