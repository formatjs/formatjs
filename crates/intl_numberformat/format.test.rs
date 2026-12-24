use formatjs_intl_numberformat::{Error, Options, registry::Registry};
use serde_json::{Value, json};

fn registry() -> Registry {
    let mut registry = Registry::default();
    registry
        .add_locale_data(include_str!(env!("FORMATJS_NUMBER_EN")))
        .unwrap();
    registry
}
fn options(value: Value) -> Options {
    serde_json::from_value(value).unwrap()
}

#[test]
fn styles_wrap_unsigned_compact_notation() {
    let registry = registry();
    let percent = registry
        .create(
            &["en".into()],
            &options(json!({
                "style":"percent", "notation":"compact"
            })),
        )
        .unwrap();
    for (value, expected) in [
        ("12.34", "1.2K%"),
        ("-12.34", "-1.2K%"),
        ("0.5", "50%"),
        ("9.994", "999%"),
        ("9.995", "1K%"),
        ("9999.5", "1M%"),
        ("-0", "-0%"),
        ("NaN", "NaN%"),
        ("Infinity", "∞%"),
        ("-Infinity", "-∞%"),
    ] {
        assert_eq!(percent.format(value).unwrap(), expected, "{value}");
    }
    assert_eq!(
        serde_json::to_value(percent.format_to_parts("12.34").unwrap()).unwrap(),
        json!([
            {"type":"integer","value":"1"},
            {"type":"decimal","value":"."},
            {"type":"fraction","value":"2"},
            {"type":"compact","value":"K"},
            {"type":"percentSign","value":"%"}
        ])
    );
    assert_eq!(percent.format_range("12", "13").unwrap(), "1.2K% – 1.3K%");
    assert_eq!(percent.format_range("12", "12").unwrap(), "~1.2K%");
    let accounting = registry
        .create(
            &["en".into()],
            &options(json!({
                "style":"currency", "currency":"USD", "currencySign":"accounting",
                "notation":"compact", "compactDisplay":"long"
            })),
        )
        .unwrap();
    assert_eq!(accounting.format("-1234").unwrap(), "($1.2 thousand)");
    assert_eq!(
        accounting.format_range("-2000", "-1000").unwrap(),
        "($2 thousand) – ($1 thousand)"
    );
    for (grouping, expected) in [
        (json!("min2"), "1,000,000,000T"),
        (json!(false), "1000000000T"),
        (json!("always"), "1,000,000,000T"),
    ] {
        let formatter = registry
            .create(
                &["en".into()],
                &options(json!({
                    "notation":"compact", "useGrouping":grouping
                })),
            )
            .unwrap();
        assert_eq!(formatter.format("1e21").unwrap(), expected);
    }
}

#[test]
fn range_collapse_preserves_endpoint_signs_and_accounting_pairs() {
    let registry = registry();
    let meter = registry
        .create(
            &["en".into()],
            &options(json!({
                "style":"unit", "unit":"meter", "unitDisplay":"long"
            })),
        )
        .unwrap();
    assert_eq!(meter.format_range("-3", "-2").unwrap(), "-3 – -2 meters");
    assert_eq!(meter.format_range("-3", "2").unwrap(), "-3–2 meters");
    let parts = meter.format_range_to_parts("-3", "-2").unwrap();
    assert_eq!(
        parts
            .iter()
            .filter(|part| part.kind == "minusSign")
            .map(|part| part.source)
            .collect::<Vec<_>>(),
        vec![Some("startRange"), Some("endRange")]
    );
}

#[test]
fn numberless_compact_template_still_keeps_style_and_sign() {
    let mut pack: Value = serde_json::from_str(include_str!(env!("FORMATJS_NUMBER_EN"))).unwrap();
    pack["data"]["numbers"]["decimal"]["latn"]["short"]["1000"] = json!({"other":"mille"});
    let mut registry = Registry::default();
    registry.add_locale_data(&pack.to_string()).unwrap();
    let percent = registry
        .create(
            &["en".into()],
            &options(json!({
                "style":"percent", "notation":"compact"
            })),
        )
        .unwrap();
    assert_eq!(percent.format("-10").unwrap(), "-mille%");
}

#[test]
fn explicit_compact_pattern_applies_to_exactly_one() {
    let mut pack: Value = serde_json::from_str(include_str!(env!("FORMATJS_NUMBER_EN"))).unwrap();
    pack["data"]["numbers"]["decimal"]["latn"]["long"]["1000"] =
        json!({"1":"mille","one":"0 millier","other":"0 mille"});
    let mut registry = Registry::default();
    registry.add_locale_data(&pack.to_string()).unwrap();
    let format = |extra: Value, value: &str| {
        let mut settings = json!({"notation":"compact","compactDisplay":"long"});
        settings
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        registry
            .create(&["en".into()], &options(settings))
            .unwrap()
            .format(value)
            .unwrap()
    };
    for (value, expected) in [
        ("999.5", "mille"),
        ("1000", "mille"),
        ("1001", "mille"),
        ("-1000", "-1 millier"),
        ("1400", "1.4 mille"),
        ("2000", "2 mille"),
    ] {
        assert_eq!(format(json!({}), value), expected, "{value}");
    }
    let one_digit = json!({"minimumFractionDigits":1});
    assert_eq!(format(one_digit.clone(), "1000"), "mille");
    assert_eq!(format(one_digit, "1100"), "1.1 mille");
    assert_eq!(format(json!({"signDisplay":"always"}), "1000"), "+mille");
}

// Romanian uses "{0} de {1}" for other, but "{0} {1}" for one and few.
#[test]
fn currency_name_pattern_follows_the_plural_category() {
    let pack: Value = serde_json::from_str(include_str!(env!("FORMATJS_NUMBER_RO"))).unwrap();
    let mut legacy = pack.clone();
    let currency = legacy["data"]["numbers"]["currency"]["latn"]
        .as_object_mut()
        .unwrap();
    assert_eq!(currency["unitPattern"], "{0} de {1}");
    assert!(currency.remove("unitPatterns").is_some());
    let create = |pack: &Value| {
        let mut registry = Registry::default();
        registry.add_locale_data(&pack.to_string()).unwrap();
        registry
            .create(
                &["ro".into()],
                &options(json!({
                    "style":"currency","currency":"EUR","currencyDisplay":"name",
                    "minimumFractionDigits":0
                })),
            )
            .unwrap()
    };
    let number = create(&pack);
    for (value, expected) in [
        ("0", "0 euro"),
        ("1", "1 euro"),
        ("5", "5 euro"),
        ("19", "19 euro"),
        ("20", "20 de euro"),
        ("100", "100 de euro"),
        ("101", "101 euro"),
        ("119", "119 euro"),
        ("120", "120 de euro"),
        ("-20", "-20 de euro"),
        ("1.5", "1,5 euro"),
    ] {
        assert_eq!(number.format(value).unwrap(), expected, "{value}");
    }
    let parts = |value| {
        number
            .format_to_parts(value)
            .unwrap()
            .into_iter()
            .map(|part| (part.kind, part.value))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        parts("19"),
        [
            ("integer", "19".into()),
            ("literal", " ".into()),
            ("currency", "euro".into())
        ]
    );
    assert_eq!(
        parts("-20"),
        [
            ("minusSign", "-".into()),
            ("integer", "20".into()),
            ("literal", " de ".into()),
            ("currency", "euro".into())
        ]
    );
    // Data generated before `unitPatterns` existed keeps its single pattern.
    assert_eq!(create(&legacy).format("19").unwrap(), "19 de euro");
}

#[test]
fn standard_decimal_signs_precede_finite_and_special_parts() {
    let number = registry()
        .create(
            &["en".into()],
            &options(json!({"signDisplay":"always","useGrouping":false})),
        )
        .unwrap();
    for (value, sign, symbol, kind, text) in [
        ("3", "plusSign", "+", "integer", "3"),
        ("-3", "minusSign", "-", "integer", "3"),
        ("0", "plusSign", "+", "integer", "0"),
        ("-0", "minusSign", "-", "integer", "0"),
        ("Infinity", "plusSign", "+", "infinity", "∞"),
        ("-Infinity", "minusSign", "-", "infinity", "∞"),
        ("NaN", "plusSign", "+", "nan", "NaN"),
    ] {
        assert_eq!(
            serde_json::to_value(number.format_to_parts(value).unwrap()).unwrap(),
            json!([
                {"type":sign,"value":symbol},
                {"type":kind,"value":text}
            ]),
            "{value}"
        );
    }
}

#[test]
fn shared_plural_selection_keeps_visible_fraction_digits() {
    let registry = registry();
    let rules = formatjs_intl_pluralrules::LocaleRules::from_json(
        r#"{"locale":"en","cardinal":{"one":"i = 1 and v = 0"},"ordinal":{},"ranges":{}}"#,
    )
    .unwrap();
    let number = registry
        .create(&["en".into()], &options(json!({"minimumFractionDigits":2})))
        .unwrap();
    let (parts, category) = number.format_decimal_with_plural("1", &rules).unwrap();
    assert_eq!(category, "other");
    assert_eq!(
        number
            .format_decimal_string_with_plural("1", &rules)
            .unwrap(),
        ("1.00".into(), "other")
    );
    assert_eq!(
        serde_json::to_value(parts).unwrap(),
        json!([
            {"type":"integer","value":"1"},
            {"type":"decimal","value":"."},
            {"type":"fraction","value":"00"}
        ])
    );
    for options in [json!({"style":"percent"}), json!({"notation":"scientific"})] {
        let number = registry
            .create(&["en".into()], &serde_json::from_value(options).unwrap())
            .unwrap();
        assert!(number.format_decimal_with_plural("1", &rules).is_err());
        assert!(
            number
                .format_decimal_string_with_plural("1", &rules)
                .is_err()
        );
    }
}

#[test]
fn huge_integer_rounding_retains_sticky_digits_and_directed_sign() {
    let registry = registry();
    let input = format!("1{}1", "0".repeat(40_000));
    let expected = format!("101{}", "0".repeat(39_999));
    let positive = registry
        .create(
            &["en".into()],
            &options(
                json!({"maximumSignificantDigits":3,"roundingMode":"ceil","useGrouping":false}),
            ),
        )
        .unwrap();
    assert_eq!(positive.format(&input).unwrap(), expected);
    let negative = registry
        .create(
            &["en".into()],
            &options(
                json!({"maximumSignificantDigits":3,"roundingMode":"floor","useGrouping":false}),
            ),
        )
        .unwrap();
    assert_eq!(
        negative.format(&format!("-{input}")).unwrap(),
        format!("-{expected}")
    );
    let scientific = registry
        .create(
            &["en".into()],
            &options(
                json!({"maximumSignificantDigits":3,"roundingMode":"ceil","notation":"scientific"}),
            ),
        )
        .unwrap();
    assert_eq!(scientific.format(&input).unwrap(), "1.01E40001");
}

#[test]
fn tiny_values_and_far_fractional_tails_keep_their_rounding_position() {
    let registry = registry();
    let significant = registry
        .create(
            &["en".into()],
            &options(json!({"maximumSignificantDigits":3})),
        )
        .unwrap();
    assert_eq!(
        significant.format("1e-300").unwrap(),
        format!("0.{}1", "0".repeat(299))
    );
    let fraction = registry
        .create(
            &["en".into()],
            &options(json!({"maximumFractionDigits":100,"roundingMode":"halfEven"})),
        )
        .unwrap();
    assert_eq!(
        fraction.format(&format!("1.{}25", "0".repeat(99))).unwrap(),
        format!("1.{}2", "0".repeat(99))
    );
    assert_eq!(
        fraction
            .format(&format!("1.{}25{}1", "0".repeat(99), "0".repeat(1000)))
            .unwrap(),
        format!("1.{}3", "0".repeat(99))
    );
}

#[test]
fn replacement_keeps_existing_formatters_while_unit_extension_updates_them() {
    let mut registry = registry();
    let decimal = registry
        .create(&["en".into()], &Options::default())
        .unwrap();
    let mut replacement: Value =
        serde_json::from_str(include_str!(env!("FORMATJS_NUMBER_EN"))).unwrap();
    replacement["data"]["numbers"]["symbols"]["latn"]["decimal"] = json!(",");
    registry.add_locale_data(&replacement.to_string()).unwrap();
    assert_eq!(decimal.format("1.5").unwrap(), "1.5");
    assert_eq!(
        registry
            .create(&["en".into()], &Options::default())
            .unwrap()
            .format("1.5")
            .unwrap(),
        "1,5"
    );
    let unit = registry
        .create(
            &["en".into()],
            &options(json!({"style":"unit","unit":"meter","unitDisplay":"long"})),
        )
        .unwrap();
    assert_eq!(unit.format("2").unwrap(), "2 meters");
    registry.add_unit_data("en", &json!({"simple":{"meter":{"long":{"one":"{0} rod","other":"{0} rods"},"short":{"other":"{0} r"},"narrow":{"other":"{0}r"}}},"compound":{}}).to_string()).unwrap();
    assert_eq!(unit.format("2").unwrap(), "2 rods");
}

#[test]
fn option_validation_ignores_only_inactive_digit_limits() {
    let registry = registry();
    assert!(matches!(
        registry.create(&["en".into()], &options(json!({"style":"currency"}))),
        Err(Error::Type("currency"))
    ));
    for value in [
        json!({"currency":"US\n"}),
        json!({"unit":"MILE"}),
        json!({"roundingIncrement":3}),
        json!({"maximumSignificantDigits":0}),
    ] {
        assert!(matches!(
            registry.create(&["en".into()], &options(value)),
            Err(Error::Range(_))
        ));
    }
    let mut inactive = options(json!({"maximumSignificantDigits":2}));
    inactive.digits.minimum_fraction_digits = Some(f64::NAN);
    assert_eq!(
        registry
            .create(&["en".into()], &inactive)
            .unwrap()
            .format("1.234")
            .unwrap(),
        "1.2"
    );
    inactive.digits.maximum_significant_digits = None;
    assert!(matches!(
        registry.create(&["en".into()], &inactive),
        Err(Error::Range(_))
    ));
}

#[test]
fn grouping_keeps_primary_secondary_and_minimum_boundaries() {
    for (pattern, cases) in [
        (
            "#,##0.###",
            [
                ("123", "123"),
                ("1234", "1,234"),
                ("1234567.5", "1,234,567.5"),
            ],
        ),
        (
            "#,##,##0.###",
            [
                ("12345", "12,345"),
                ("123456", "1,23,456"),
                ("1234567.5", "12,34,567.5"),
            ],
        ),
    ] {
        let mut pack: Value =
            serde_json::from_str(include_str!(env!("FORMATJS_NUMBER_EN"))).unwrap();
        pack["data"]["numbers"]["decimal"]["latn"]["standard"] = json!(pattern);
        let mut registry = Registry::default();
        registry.add_locale_data(&pack.to_string()).unwrap();
        let number = registry
            .create(&["en".into()], &options(json!({"useGrouping":"always"})))
            .unwrap();
        for (input, expected) in cases {
            assert_eq!(
                number.format(input).unwrap(),
                expected,
                "{pattern}: {input}"
            );
        }
        let minimum = registry
            .create(&["en".into()], &options(json!({"useGrouping":"min2"})))
            .unwrap();
        assert_eq!(minimum.format("1234").unwrap(), "1234");
        assert_eq!(minimum.format("12345").unwrap(), "12,345");
        if pattern == "#,##,##0.###" {
            assert_eq!(
                serde_json::to_value(number.format_to_parts("-1234567.5").unwrap()).unwrap(),
                json!([
                    {"type":"minusSign","value":"-"},
                    {"type":"integer","value":"12"},
                    {"type":"group","value":","},
                    {"type":"integer","value":"34"},
                    {"type":"group","value":","},
                    {"type":"integer","value":"567"},
                    {"type":"decimal","value":"."},
                    {"type":"fraction","value":"5"}
                ])
            );
        }
    }
}

#[test]
fn decimal_text_preserves_grouping_thresholds_and_multibyte_symbols() {
    let rules = formatjs_intl_pluralrules::LocaleRules::from_json(
        r#"{"locale":"en","cardinal":{"one":"i = 1 and v = 0"},"ordinal":{},"ranges":{}}"#,
    )
    .unwrap();
    let mut pack: Value = serde_json::from_str(include_str!(env!("FORMATJS_NUMBER_EN"))).unwrap();
    pack["data"]["numbers"]["minimumGroupingDigits"] = json!(2);
    pack["data"]["numbers"]["symbols"]["latn"]["decimal"] = json!("٫");
    pack["data"]["numbers"]["symbols"]["latn"]["group"] = json!(" ");
    let mut registry = Registry::default();
    registry.add_locale_data(&pack.to_string()).unwrap();
    for (settings, input, expected) in [
        (json!({}), "1234.5", "1234٫5"),
        (json!({}), "12345.5", "12 345٫5"),
        (json!({}), "999999.9995", "1 000 000"),
        (json!({"useGrouping":"min2"}), "1234.5", "1234٫5"),
        (json!({"useGrouping":"always"}), "1234.5", "1 234٫5"),
        (json!({"useGrouping":false}), "12345.5", "12345٫5"),
        (json!({}), "-1234.5", "-1234٫5"),
        (json!({}), "NaN", "NaN"),
        (json!({}), "Infinity", "∞"),
    ] {
        let number = registry.create(&["en".into()], &options(settings)).unwrap();
        let (text, category) = number
            .format_decimal_string_with_plural(input, &rules)
            .unwrap();
        assert_eq!(text, expected, "{input}");
        let (parts, parts_category) = number.format_decimal_with_plural(input, &rules).unwrap();
        assert_eq!(
            parts
                .iter()
                .map(|part| part.value.as_str())
                .collect::<String>(),
            text
        );
        assert_eq!(category, parts_category);
    }
}
#[test]
fn decimal_text_keeps_signs_digit_mapping_rounding_and_pattern_fallback() {
    let rules = formatjs_intl_pluralrules::LocaleRules::from_json(
        r#"{"locale":"en","cardinal":{"one":"i = 1 and v = 0"},"ordinal":{},"ranges":{}}"#,
    )
    .unwrap();
    let registry = registry();
    for (settings, input, expected, category) in [
        (json!({}), "1.9996", "2", "other"),
        (json!({"signDisplay":"always"}), "1", "+1", "one"),
        (json!({"numberingSystem":"arab"}), "1", "١", "one"),
    ] {
        let number = registry.create(&["en".into()], &options(settings)).unwrap();
        assert_eq!(
            number
                .format_decimal_string_with_plural(input, &rules)
                .unwrap(),
            (expected.into(), category)
        );
    }
    let mut pack: Value = serde_json::from_str(include_str!(env!("FORMATJS_NUMBER_EN"))).unwrap();
    pack["data"]["numbers"]["decimal"]["latn"]["standard"] = json!("#,##,##0.###");
    let mut registry = Registry::default();
    registry.add_locale_data(&pack.to_string()).unwrap();
    let number = registry
        .create(&["en".into()], &Options::default())
        .unwrap();
    assert_eq!(
        number
            .format_decimal_string_with_plural("-1234567.5", &rules)
            .unwrap(),
        ("-12,34,567.5".into(), "other")
    );
}

#[test]
fn generated_and_legacy_pattern_packs_match() {
    let compiled = registry();
    let mut pack: Value = serde_json::from_str(include_str!(env!("FORMATJS_NUMBER_EN"))).unwrap();
    assert!(
        pack["data"]["numbers"]
            .as_object_mut()
            .unwrap()
            .remove("patternPlans")
            .is_some()
    );
    let mut legacy = Registry::default();
    legacy.add_locale_data(&pack.to_string()).unwrap();
    for profile in [
        json!({}),
        json!({"style":"percent"}),
        json!({"style":"percent","notation":"compact"}),
        json!({"style":"currency","currency":"CHF","currencyDisplay":"code"}),
        json!({"style":"currency","currency":"USD","currencySign":"accounting"}),
        json!({"notation":"scientific"}),
        json!({"notation":"compact"}),
        json!({"style":"currency","currency":"USD","notation":"compact"}),
        json!({"style":"currency","currency":"USD","currencySign":"accounting","notation":"compact","compactDisplay":"long"}),
    ] {
        for sign in ["auto", "always", "never"] {
            let mut profile = profile.clone();
            profile["signDisplay"] = json!(sign);
            let options = options(profile);
            let compiled = compiled.create(&["en".into()], &options).unwrap();
            let legacy = legacy.create(&["en".into()], &options).unwrap();
            for value in ["0", "-0", "-12345.5", "1.025", "Infinity", "NaN", "1e21"] {
                assert_eq!(
                    compiled.format_to_parts(value).unwrap(),
                    legacy.format_to_parts(value).unwrap()
                );
            }
            for (start, end) in [
                ("1.00001", "1.00002"),
                ("-1.00002", "-1.00001"),
                ("-0", "0"),
            ] {
                assert_eq!(
                    compiled.format_range_to_parts(start, end).unwrap(),
                    legacy.format_range_to_parts(start, end).unwrap()
                );
            }
        }
    }
}

#[test]
fn malformed_compiled_pattern_indices_are_rejected() {
    for field in ["parts", "variants"] {
        let mut pack: Value =
            serde_json::from_str(include_str!(env!("FORMATJS_NUMBER_EN"))).unwrap();
        let patterns = &mut pack["data"]["numbers"]["patternPlans"];
        if field == "parts" {
            patterns["plans"][0] = json!([3, 3, usize::MAX]);
        } else {
            patterns["standard"]["#,##0.###"] = json!(vec![usize::MAX; 6]);
        }
        assert!(matches!(
            Registry::default().add_locale_data(&pack.to_string()),
            Err(Error::InvalidData(_))
        ));
    }
}

#[test]
fn exponent_preview_keeps_directed_signs_and_rollover() {
    let registry = registry();
    for (notation, input, ceil, floor) in [
        ("scientific", "1250", "2E3", "1E3"),
        ("scientific", "-1250", "-1E3", "-2E3"),
        ("engineering", "1250", "2E3", "1E3"),
        ("engineering", "-1250", "-1E3", "-2E3"),
        ("compact", "1250", "2K", "1K"),
        ("compact", "-1250", "-1K", "-2K"),
    ] {
        for (mode, expected) in [("ceil", ceil), ("floor", floor)] {
            let number = registry
                .create(
                    &["en".into()],
                    &options(json!({
                        "notation":notation,"roundingMode":mode,"maximumFractionDigits":0
                    })),
                )
                .unwrap();
            assert_eq!(
                number.format(input).unwrap(),
                expected,
                "{notation} {mode} {input}"
            );
        }
    }
    for (notation, input, expected) in [
        ("scientific", "999.5", "1E3"),
        ("scientific", "-999.5", "-1E3"),
        ("engineering", "999500", "1E6"),
        ("engineering", "-999500", "-1E6"),
        ("compact", "999500", "1M"),
        ("compact", "-999500", "-1M"),
    ] {
        let number = registry
            .create(
                &["en".into()],
                &options(json!({
                    "notation":notation,"maximumSignificantDigits":3
                })),
            )
            .unwrap();
        assert_eq!(
            number.format(input).unwrap(),
            expected,
            "{notation} {input}"
        );
    }
}

#[test]
fn fast_path_matches_format_to_parts_across_styles_and_rounding_modes() {
    let registry = registry();
    let check_formatter = |opts: serde_json::Value| {
        let nf = registry
            .create(&["en".into()], &options(opts.clone()))
            .unwrap();
        let f64_inputs = [
            0.0,
            -0.0,
            1.0,
            -1.0,
            0.005,
            -0.005,
            0.753,
            -0.753,
            1.005,
            -1.005,
            1.25,
            2.25,
            9.995,
            -9.995,
            99.999,
            -0.0001,
            123456.78,
            -123456.78,
            1_000_000.0,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ];
        for v in f64_inputs {
            let expected_str_input = if v.is_nan() {
                "NaN".to_string()
            } else if v.is_infinite() {
                if v.is_sign_negative() {
                    "-Infinity".to_string()
                } else {
                    "Infinity".to_string()
                }
            } else if v == 0.0 {
                if v.is_sign_negative() {
                    "-0".to_string()
                } else {
                    "0".to_string()
                }
            } else {
                v.to_string()
            };
            let from_parts: String = nf
                .format_to_parts(&expected_str_input)
                .unwrap()
                .into_iter()
                .map(|p| p.value)
                .collect();
            assert_eq!(
                nf.format_f64(v).unwrap(),
                from_parts,
                "format_f64 mismatch for v={v} opts={opts}"
            );
            assert_eq!(
                nf.format(&expected_str_input).unwrap(),
                from_parts,
                "format mismatch for s={expected_str_input} opts={opts}"
            );
        }
    };

    check_formatter(json!({}));
    check_formatter(json!({"style": "currency", "currency": "USD"}));
    check_formatter(json!({"style": "currency", "currency": "USD", "currencyDisplay": "code"}));
    check_formatter(json!({"style": "currency", "currency": "USD", "currencySign": "accounting"}));
    check_formatter(json!({"style": "percent"}));
    check_formatter(
        json!({"style": "percent", "minimumFractionDigits": 2, "maximumFractionDigits": 2}),
    );
    check_formatter(
        json!({"minimumIntegerDigits": 5, "minimumFractionDigits": 2, "maximumFractionDigits": 2, "trailingZeroDisplay": "stripIfInteger"}),
    );

    for sign_display in ["auto", "never", "always", "exceptZero", "negative"] {
        check_formatter(json!({"signDisplay": sign_display, "maximumFractionDigits": 2}));
    }
    for rounding_mode in [
        "halfExpand",
        "ceil",
        "floor",
        "expand",
        "trunc",
        "halfCeil",
        "halfFloor",
        "halfTrunc",
        "halfEven",
    ] {
        check_formatter(json!({
            "roundingMode": rounding_mode,
            "minimumFractionDigits": 0,
            "maximumFractionDigits": 2
        }));
    }
}
