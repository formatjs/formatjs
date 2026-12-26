import com.ibm.icu.number.FormattedNumber;
import com.ibm.icu.number.LocalizedNumberFormatter;
import com.ibm.icu.number.LocalizedNumberRangeFormatter;
import com.ibm.icu.number.NumberFormatter;
import com.ibm.icu.number.NumberRangeFormatter;
import com.ibm.icu.number.UnlocalizedNumberFormatter;
import com.ibm.icu.text.PluralRules;
import com.ibm.icu.util.ULocale;
import com.ibm.icu.util.VersionInfo;
import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;

public class IntlPluralRulesCompactOracle {
    private record Profile(String options, String skeleton) {}

    // Locales spanning every CLDR compact plural sensitivity class:
    // - compact c/e operands: fr, es, it, ca, pt, pt-PT, lld, vec, scn
    // - % modulo (cardinal/ordinal): en, ru, pl, ar, ro, uk, sr, sl, lt, lv, be, sv, az
    // - fractional v/w/f/t operands: cs, sk, he, de, nl
    // - 0-matching rules (roundingIncrement -> 0K): hi, cy, fa, zu, bn
    // - CJK 10^4 scale & non-compact-sensitive: ja, zh, ko, gl
    private static final String[] LOCALES = {
        "fr", "es", "it", "ca", "pt", "pt-PT", "lld", "vec", "scn",
        "en", "ru", "pl", "ar", "ro", "uk", "sr", "sl", "lt", "lv", "be", "sv", "az",
        "cs", "sk", "he", "de", "nl",
        "hi", "cy", "fa", "zu", "bn",
        "ja", "zh", "ko", "gl",
    };

    private static final List<Profile> PROFILES = List.of(
        new Profile("{\"notation\":\"compact\"}", "compact-short rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"compactDisplay\":\"long\"}", "compact-long rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"minimumFractionDigits\":0,\"maximumFractionDigits\":0}", "compact-short precision-integer rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"minimumFractionDigits\":0,\"maximumFractionDigits\":2}", "compact-short .## rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"minimumFractionDigits\":2,\"maximumFractionDigits\":2}", "compact-short .00 rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"minimumFractionDigits\":1,\"maximumFractionDigits\":3}", "compact-short .0## rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"minimumSignificantDigits\":1,\"maximumSignificantDigits\":2}", "compact-short @# rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"minimumSignificantDigits\":2,\"maximumSignificantDigits\":3}", "compact-short @@# rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"minimumSignificantDigits\":1,\"maximumSignificantDigits\":4}", "compact-short @### rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"maximumFractionDigits\":0,\"maximumSignificantDigits\":2,\"roundingPriority\":\"morePrecision\"}", "compact-short ./@#r rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"maximumFractionDigits\":0,\"maximumSignificantDigits\":2,\"roundingPriority\":\"lessPrecision\"}", "compact-short ./@#s rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"maximumFractionDigits\":1,\"maximumSignificantDigits\":3,\"roundingPriority\":\"morePrecision\"}", "compact-short .#/@##r rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"maximumFractionDigits\":1,\"maximumSignificantDigits\":3,\"roundingPriority\":\"lessPrecision\"}", "compact-short .#/@##s rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"minimumFractionDigits\":2,\"maximumFractionDigits\":2,\"trailingZeroDisplay\":\"stripIfInteger\"}", "compact-short .00/w rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"roundingMode\":\"ceil\"}", "compact-short rounding-mode-ceiling"),
        new Profile("{\"notation\":\"compact\",\"roundingMode\":\"floor\"}", "compact-short rounding-mode-floor"),
        new Profile("{\"notation\":\"compact\",\"roundingMode\":\"expand\"}", "compact-short rounding-mode-up"),
        new Profile("{\"notation\":\"compact\",\"roundingMode\":\"trunc\"}", "compact-short rounding-mode-down"),
        new Profile("{\"notation\":\"compact\",\"roundingMode\":\"halfTrunc\"}", "compact-short rounding-mode-half-down"),
        new Profile("{\"notation\":\"compact\",\"roundingMode\":\"halfEven\"}", "compact-short rounding-mode-half-even"),
        new Profile("{\"notation\":\"compact\",\"minimumFractionDigits\":0,\"maximumFractionDigits\":0,\"roundingIncrement\":5}", "compact-short precision-increment/5 rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"minimumFractionDigits\":1,\"maximumFractionDigits\":1,\"roundingIncrement\":5}", "compact-short precision-increment/0.5 rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"minimumIntegerDigits\":2}", "compact-short integer-width/+00 rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"compactDisplay\":\"long\",\"roundingMode\":\"trunc\"}", "compact-long rounding-mode-down"),
        new Profile("{\"notation\":\"compact\",\"compactDisplay\":\"long\",\"minimumFractionDigits\":2,\"maximumFractionDigits\":2}", "compact-long .00 rounding-mode-half-up")
    );

    private static final String[] VALUES = {
        "0", "1", "2", "1.5",
        "999", "999.5", "999.9",
        "1000", "1001", "1050", "1100", "1200", "1250", "1500", "1999", "2000", "2100",
        "9999", "10000", "11000", "12000", "21000",
        "99999", "100000",
        "999499", "999500", "999999",
        "1000000", "1000001", "1100000", "1200000", "1500000", "2000000",
        "9999999", "10000000",
        "999999999", "1000000000", "1500000000",
        "-999", "-1000", "-1200", "-999999", "-1000000",
    };

    private static final List<Profile> RANGE_PROFILES = List.of(
        new Profile("{\"notation\":\"compact\"}", "compact-short rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"compactDisplay\":\"long\"}", "compact-long rounding-mode-half-up"),
        new Profile("{\"notation\":\"compact\",\"roundingMode\":\"trunc\"}", "compact-short rounding-mode-down"),
        new Profile("{\"notation\":\"compact\",\"minimumFractionDigits\":0,\"maximumFractionDigits\":0}", "compact-short precision-integer rounding-mode-half-up")
    );

    private static final String[][] RANGE_PAIRS = {
        {"0", "1000"},
        {"1", "1000"},
        {"999", "1000"},
        {"1000", "2000"},
        {"1200", "1500"},
        {"1000", "1000000"},
        {"999500", "1000000"},
        {"999999", "1000000"},
        {"1000000", "2000000"},
        {"1000000", "1500000"},
        {"-1000000", "-999999"},
    };

    public static void main(String[] args) throws Exception {
        if (VersionInfo.ICU_VERSION.getMajor() != 79) {
            throw new AssertionError("ICU 79 required");
        }
        if (args.length == 2 && args[1].equals("--ranges")) {
            ranges(args[0]);
            return;
        }
        List<String> rows = new ArrayList<>();
        rows.add("locale\ttype\toptions\tskeleton\tvalue\tcategory");
        for (String tag : LOCALES) {
            ULocale locale = ULocale.forLanguageTag(tag);
            for (PluralRules.PluralType type : PluralRules.PluralType.values()) {
                PluralRules rules = PluralRules.forLocale(locale, type);
                String typeName = type == PluralRules.PluralType.CARDINAL ? "cardinal" : "ordinal";
                for (Profile profile : PROFILES) {
                    LocalizedNumberFormatter formatter =
                        NumberFormatter.forSkeleton(profile.skeleton).locale(locale);
                    for (String value : VALUES) {
                        FormattedNumber formatted = formatter.format(new BigDecimal(value));
                        rows.add(String.join(
                            "\t",
                            tag,
                            typeName,
                            profile.options,
                            profile.skeleton,
                            value,
                            rules.select(formatted)
                        ));
                    }
                }
            }
        }
        int expected = LOCALES.length * 2 * PROFILES.size() * VALUES.length + 1;
        if (rows.size() != expected) {
            throw new AssertionError("Incomplete compact plural matrix: " + rows.size() + " != " + expected);
        }
        Files.write(Paths.get(args[0]), rows, StandardCharsets.UTF_8);
    }

    private static void ranges(String output) throws Exception {
        List<String> rows = new ArrayList<>();
        rows.add("locale\toptions\tskeleton\tstart\tend\tstartCategory\tendCategory\ticuRaw\ticuEcmaIdentity");
        for (String tag : LOCALES) {
            ULocale locale = ULocale.forLanguageTag(tag);
            PluralRules rules = PluralRules.forLocale(locale, PluralRules.PluralType.CARDINAL);
            for (Profile profile : RANGE_PROFILES) {
                UnlocalizedNumberFormatter base = NumberFormatter.forSkeleton(profile.skeleton);
                LocalizedNumberFormatter single = base.locale(locale);
                LocalizedNumberRangeFormatter rangeFormatter = NumberRangeFormatter.withLocale(locale)
                    .numberFormatterBoth(base)
                    .identityFallback(NumberRangeFormatter.RangeIdentityFallback.SINGLE_VALUE);
                for (String[] pair : RANGE_PAIRS) {
                    BigDecimal start = new BigDecimal(pair[0]);
                    BigDecimal end = new BigDecimal(pair[1]);
                    FormattedNumber fStart = single.format(start);
                    FormattedNumber fEnd = single.format(end);
                    String startCat = rules.select(fStart);
                    String endCat = rules.select(fEnd);
                    String raw = rules.select(rangeFormatter.formatRange(start, end));
                    // ECMA-402 §17.5.4 step 6 short-circuits equal formatted endpoints
                    // (same rounded mathematical value and formatted output).
                    boolean sameFormatted = fStart.toString().equals(fEnd.toString())
                        && fStart.toBigDecimal().compareTo(fEnd.toBigDecimal()) == 0;
                    String ecma = sameFormatted ? startCat : raw;
                    rows.add(String.join(
                        "\t",
                        tag,
                        profile.options,
                        profile.skeleton,
                        pair[0],
                        pair[1],
                        startCat,
                        endCat,
                        raw,
                        ecma
                    ));
                }
            }
        }
        int expected = LOCALES.length * RANGE_PROFILES.size() * RANGE_PAIRS.length + 1;
        if (rows.size() != expected) {
            throw new AssertionError("Incomplete compact plural range matrix: " + rows.size() + " != " + expected);
        }
        Files.write(Paths.get(output), rows, StandardCharsets.UTF_8);
    }
}
