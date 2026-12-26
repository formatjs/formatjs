use formatjs_intl_pluralrules::{
    Error, LocaleRules,
    instance::{Options, PluralRules},
};
use std::sync::Arc;

#[test]
fn instances_share_owned_payloads_but_keep_independent_rounding() {
    let payload = Arc::new(
        LocaleRules::from_json(
            r#"{"locale":"en","cardinal":{"one":"i = 1 and v = 0"},"ordinal":{}}"#,
        )
        .unwrap(),
    );
    let standard = PluralRules::new(payload.clone(), &Options::default()).unwrap();
    let padded = PluralRules::new(
        payload.clone(),
        &serde_json::from_str(r#"{"minimumFractionDigits":2}"#).unwrap(),
    )
    .unwrap();
    drop(payload);
    assert_eq!(standard.select("1").unwrap(), "one");
    assert_eq!(padded.select("1").unwrap(), "other");
    assert_eq!(standard.select_range("1.0001", "1.0002").unwrap(), "one");
    assert!(matches!(
        standard.select_range("NaN", "invalid"),
        Err(Error::InvalidRange)
    ));
    assert_eq!(standard.select("Infinity").unwrap(), "other");
}

#[test]
fn compact_selection_rounds_before_applying_rules() {
    let rules = Arc::new(
        LocaleRules::from_json(
            r#"{"locale":"fr","cardinal":{"one":"i = 0,1","many":"e = 0 and i != 0 and i % 1000000 = 0 and v = 0 or e != 0..5"},"ordinal":{},"ranges":{"cardinal":{"one_other":"other","many_many":"many"}},"compactExponents":{"short":{"3":3,"6":6,"9":9,"12":12}}}"#,
        )
        .unwrap(),
    );
    let options = Options {
        notation: Some("compact".into()),
        ..Options::default()
    };
    let compact = PluralRules::new(Arc::clone(&rules), &options).unwrap();
    assert_eq!(compact.select("0").unwrap(), "one");
    assert_eq!(compact.select("999499").unwrap(), "other");
    assert_eq!(compact.select("999999").unwrap(), "many");
    assert_eq!(compact.select("999999999").unwrap(), "many");
    assert_eq!(compact.select("1e6").unwrap(), "many");
    assert_eq!(
        compact.select_input("-999999", false, false).unwrap(),
        "many"
    );
    assert_eq!(compact.select_range("999999", "1000000").unwrap(), "many");
    // Exponent-aware select_range: 1 ("1", exp=0) and 1000 ("1", exp=3) are distinct.
    assert_eq!(compact.select_range("1", "1000").unwrap(), "other");
    assert_eq!(compact.select_range("0", "1000").unwrap(), "other");

    // Sign preservation for directed rounding near the 1M carry boundary.
    let ceil: Options =
        serde_json::from_str(r#"{"notation":"compact","roundingMode":"ceil"}"#).unwrap();
    let floor: Options =
        serde_json::from_str(r#"{"notation":"compact","roundingMode":"floor"}"#).unwrap();
    assert_eq!(
        PluralRules::new(Arc::clone(&rules), &ceil)
            .unwrap()
            .select_input("-999999", false, false)
            .unwrap(),
        "other"
    );
    assert_eq!(
        PluralRules::new(Arc::clone(&rules), &floor)
            .unwrap()
            .select_input("-999999", false, false)
            .unwrap(),
        "many"
    );

    // Huge integer (>32,765 digits) scales by 10^-12 into a huge decimal safely.
    let huge = "7".repeat(40_000);
    assert_eq!(compact.select(&huge).unwrap(), "many");
}

#[test]
fn compact_selection_left_shifts_operands_and_respects_precision() {
    let ru = Arc::new(
        LocaleRules::from_json(
            r#"{"locale":"ru","cardinal":{"one":"v = 0 and i % 10 = 1 and i % 100 != 11","few":"v = 0 and i % 10 = 2..4 and i % 100 != 12..14","many":"v = 0 and i % 10 = 0 or v = 0 and i % 10 = 5..9 or v = 0 and i % 100 = 11..14"},"ordinal":{},"compactExponents":{"short":{"3":3,"6":6,"9":9,"12":12}}}"#,
        )
        .unwrap(),
    );
    let compact: Options = serde_json::from_str(r#"{"notation":"compact"}"#).unwrap();
    let compact_fd4: Options =
        serde_json::from_str(r#"{"notation":"compact","maximumFractionDigits":4}"#).unwrap();
    assert_eq!(
        PluralRules::new(Arc::clone(&ru), &compact)
            .unwrap()
            .select("1200")
            .unwrap(),
        "many"
    );
    let precise = PluralRules::new(ru, &compact_fd4).unwrap();
    assert_eq!(precise.select("1001").unwrap(), "one");
    assert_eq!(precise.select("1234.5").unwrap(), "other");

    let cs = Arc::new(
        LocaleRules::from_json(
            r#"{"locale":"cs","cardinal":{"one":"i = 1 and v = 0","few":"i = 2..4 and v = 0","many":"v != 0"},"ordinal":{},"compactExponents":{"short":{"3":3,"6":6,"9":9,"12":12}}}"#,
        )
        .unwrap(),
    );
    let compact_fd1: Options =
        serde_json::from_str(r#"{"notation":"compact","maximumFractionDigits":1}"#).unwrap();
    assert_eq!(
        PluralRules::new(cs, &compact_fd1)
            .unwrap()
            .select("1000.5")
            .unwrap(),
        "other"
    );

    let en = Arc::new(
        LocaleRules::from_json(
            r#"{"locale":"en","cardinal":{"one":"i = 1 and v = 0"},"ordinal":{"one":"n % 10 = 1 and n % 100 != 11"},"compactExponents":{"short":{"3":3,"6":6,"9":9,"12":12}}}"#,
        )
        .unwrap(),
    );
    let ord: Options = serde_json::from_str(r#"{"type":"ordinal","notation":"compact"}"#).unwrap();
    assert_eq!(
        PluralRules::new(en, &ord).unwrap().select("1001").unwrap(),
        "other"
    );
}

#[test]
fn constructor_validation_precedes_digit_resolution() {
    let payload =
        Arc::new(LocaleRules::from_json(r#"{"locale":"en","cardinal":{},"ordinal":{}}"#).unwrap());
    for (options, name) in [
        (
            r#"{"type":"invalid","notation":"invalid","minimumIntegerDigits":0}"#,
            "type",
        ),
        (
            r#"{"notation":"invalid","compactDisplay":"invalid","minimumIntegerDigits":0}"#,
            "notation",
        ),
        (
            r#"{"compactDisplay":"invalid","minimumIntegerDigits":0}"#,
            "compactDisplay",
        ),
    ] {
        assert!(
            matches!(PluralRules::new(payload.clone(), &serde_json::from_str(options).unwrap()), Err(Error::InvalidOption(value)) if value == name)
        );
    }
    let compact = PluralRules::new(
        payload,
        &serde_json::from_str(r#"{"notation":"compact","compactDisplay":"long"}"#).unwrap(),
    )
    .unwrap();
    let mut first = compact.resolved_options();
    first.plural_categories.clear();
    assert_eq!(compact.resolved_options().plural_categories, ["other"]);
    assert_eq!(compact.resolved_options().compact_display, Some("long"));
}

#[test]
fn primitive_text_normalization_preserves_exact_values_and_number_range() {
    let payload = Arc::new(LocaleRules::from_json(r#"{"locale":"en","cardinal":{"one":"i = 1 and v = 0"},"ordinal":{"one":"n % 10 = 1 and n % 100 != 11","two":"n % 10 = 2 and n % 100 != 12","few":"n % 10 = 3 and n % 100 != 13"}}"#).unwrap());
    let rules = PluralRules::new(payload.clone(), &Options::default()).unwrap();
    for value in [
        "1.",
        "+1",
        "1e+0",
        "1e-0",
        "0x1",
        "0O1",
        "0b1",
        "\u{FEFF}1\u{A0}",
    ] {
        assert_eq!(
            rules.select_mathematical(value, false).unwrap(),
            "one",
            "{value}"
        );
    }
    for value in [
        ".",
        "--1",
        "+0x1",
        "1e3junk",
        "\u{85}1",
        "NaN",
        "1e9999",
        "0e9999999999999999999999",
    ] {
        assert_eq!(
            rules.select_mathematical(value, false).unwrap(),
            "other",
            "{value}"
        );
    }
    assert_eq!(
        rules
            .select_mathematical(&format!("1{}e-40000", "0".repeat(40_000)), false)
            .unwrap(),
        "other"
    );
    let ceil = PluralRules::new(
        payload.clone(),
        &serde_json::from_str(r#"{"roundingMode":"ceil","maximumFractionDigits":0}"#).unwrap(),
    )
    .unwrap();
    assert_eq!(ceil.select_mathematical("1e-9999", false).unwrap(), "other");
    let ordinal = PluralRules::new(
        payload.clone(),
        &serde_json::from_str(r#"{"type":"ordinal"}"#).unwrap(),
    )
    .unwrap();
    assert_eq!(
        ordinal
            .select_mathematical("0x20000000000001", false)
            .unwrap(),
        "few"
    );
    let huge = format!("1{}3", "0".repeat(39_998));
    assert_eq!(ordinal.select_mathematical(&huge, true).unwrap(), "few");
    assert_eq!(ordinal.select_mathematical(&huge, false).unwrap(), "other");
    let half_trunc = PluralRules::new(
        payload,
        &serde_json::from_str(
            r#"{"type":"ordinal","roundingMode":"halfTrunc","maximumFractionDigits":0}"#,
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        half_trunc
            .select_mathematical(&format!("1.5{}1", "0".repeat(40_000)), false)
            .unwrap(),
        "two"
    );
    assert_eq!(
        half_trunc
            .select_mathematical(&format!("1.5{}", "0".repeat(40_000)), false)
            .unwrap(),
        "one"
    );
}

#[test]
fn canonical_mathematical_text_matches_exponent_path_at_number_boundaries() {
    use formatjs_intl_pluralrules::mathematical::to_mathematical_value;
    let boundary_integer = "9".repeat(308);
    let boundary_fraction = "0.".to_owned() + &"0".repeat(305) + "1";
    let negative_fraction = "-0.".to_owned() + &"0".repeat(304) + "1";
    for input in [
        "0",
        "-0",
        "3",
        "-3",
        "1234.5",
        "-0.001",
        "9007199254740993",
        boundary_integer.as_str(),
        boundary_fraction.as_str(),
        negative_fraction.as_str(),
    ] {
        assert_eq!(to_mathematical_value(input, false), input);
        assert_eq!(to_mathematical_value(&format!("{input}e0"), false), input);
    }
    for (input, expected) in [
        ("00", "0"),
        ("-00.0", "-0"),
        ("01.25", "1.25"),
        ("1.250", "1.25"),
        ("1.", "1"),
        (".25", "0.25"),
        ("+1.25", "1.25"),
        ("1..2", "NaN"),
        ("-", "NaN"),
        ("1e309", "Infinity"),
        ("-1e-9999", "-0"),
    ] {
        assert_eq!(to_mathematical_value(input, false), expected, "{input}");
    }
    assert_eq!(to_mathematical_value(&"9".repeat(309), false), "Infinity");
    let finite_long = "1".to_owned() + &"0".repeat(308);
    assert_eq!(to_mathematical_value(&finite_long, false), finite_long);
}

#[test]
fn mathematical_records_retain_source_precision_and_primitive_kind() {
    use formatjs_intl_pluralrules::mathematical::MathematicalValue;
    for (input, expected, digits, fraction) in [
        ("001.00", "1", 3, 2),
        (".00100", "0.001", 3, 5),
        ("1.20e1", "12", 3, 1),
        ("1.20e-1", "0.12", 3, 3),
        ("0.00e1", "0", 3, 1),
        ("-0.00e-1", "-0", 3, 3),
        ("1e-400", "0", 1, 400),
        ("1.00e400", "Infinity", 0, 0),
        ("0x001", "1", 0, 0),
        ("", "0", 0, 0),
        ("oops", "NaN", 0, 0),
    ] {
        let value = MathematicalValue::from_input(input, false, true);
        assert_eq!(
            (
                value.value.as_str(),
                value.string_digit_count,
                value.string_fraction_digit_count
            ),
            (expected, digits, fraction),
            "{input}"
        );
    }
    for bigint in [false, true] {
        let value = MathematicalValue::from_input("1", bigint, false);
        assert_eq!(
            (value.string_digit_count, value.string_fraction_digit_count),
            (0, 0)
        );
    }
}
