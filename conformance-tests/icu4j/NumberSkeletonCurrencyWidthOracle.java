import com.ibm.icu.number.NumberFormatter;
import com.ibm.icu.util.ULocale;
import com.ibm.icu.util.VersionInfo;
import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

public class NumberSkeletonCurrencyWidthOracle {
    public static void main(String[] args) throws Exception {
        if (VersionInfo.ICU_VERSION.getMajor() != 79 || VersionInfo.ICU_VERSION.getMinor() != 1)
            throw new AssertionError("ICU4J 79.1 required");
        // ECMA-402 currencyDisplay has no value for unit-width-hidden, so that width is not compared.
        String[] widths = {
            "", " unit-width-short", " unit-width-iso-code", " unit-width-narrow", " unit-width-full-name"
        };
        // ICU rounds ties to even and ECMA-402 rounds them away from zero, so no value is a tie.
        List<String> rows = new ArrayList<>();
        rows.add("locale\tskeleton\tvalue\texpected");
        for (String locale : new String[]{"en", "de", "fr", "ja", "ru", "sv", "zh"})
            for (String currency : new String[]{"USD", "CAD", "EUR", "GBP", "JPY", "SEK"})
                for (String width : widths) {
                    String skeleton = "currency/" + currency + width;
                    var formatter = NumberFormatter.forSkeleton(skeleton).locale(ULocale.forLanguageTag(locale));
                    for (String value : new String[]{"1", "2", "-5", "1234.56"})
                        rows.add(String.join("\t", locale, skeleton, value,
                            formatter.format(new BigDecimal(value)).toString()));
                }
        Files.write(Path.of(args[0]), rows, StandardCharsets.UTF_8);
        System.out.println(rows.size() - 1 + " ICU4J currency-width fixtures");
    }
}
