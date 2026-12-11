use formatjs_intl_supportedvaluesof::{
    InvalidKey, Key, Observation, candidates, supported_values_of,
};

fn resolved(value: &str) -> Option<Observation> {
    Some(Observation {
        resolved: Some(value.to_owned()),
        formatted: None,
    })
}

#[test]
fn keys_are_exact_and_invalid_keys_never_probe() {
    for key in Key::ALL {
        assert_eq!(key.as_str().parse::<Key>(), Ok(key));
    }
    for key in [
        "",
        "Calendar",
        "calendars",
        "numberingsystem",
        "timezone",
        "unit\0",
        "undefined",
        "null",
    ] {
        assert_eq!(
            supported_values_of(key, |_, _, _| panic!("invalid key probed")),
            Err(InvalidKey)
        );
    }
}

#[test]
fn lists_are_sorted_unique_and_runtime_specific() {
    for key in Key::ALL {
        let values = supported_values_of(key.as_str(), |_, value, _| {
            Some(Observation {
                resolved: Some(value.to_owned()),
                formatted: Some("supported name".to_owned()),
            })
        })
        .unwrap();
        assert!(!values.is_empty(), "{key:?}");
        assert!(values.windows(2).all(|pair| pair[0] < pair[1]), "{key:?}");
        if !matches!(key, Key::Unit | Key::NumberingSystem) {
            let required = match key {
                Key::Calendar => vec!["iso8601".to_owned()],
                Key::TimeZone => vec!["UTC".to_owned()],
                _ => vec![],
            };
            assert_eq!(
                supported_values_of(key.as_str(), |_, _, _| None),
                Ok(required)
            );
        }
    }
}

#[test]
fn aliases_and_formatter_fallbacks_are_not_advertised() {
    for key in ["calendar", "collation"] {
        let values = supported_values_of(key, |_, value, _| {
            if ["gregory", "emoji"].contains(&value) {
                resolved(value)
            } else {
                resolved("fallback")
            }
        })
        .unwrap();
        let expected = if key == "calendar" {
            vec!["gregory", "iso8601"]
        } else {
            vec!["emoji"]
        };
        assert_eq!(values, expected, "{key}");
    }
    let calendars = supported_values_of("calendar", |_, value, _| {
        resolved(if value == "islamicc" {
            "islamic-civil"
        } else {
            value
        })
    })
    .unwrap();
    assert!(calendars.contains(&"gregory".to_owned()));
    assert!(!calendars.contains(&"islamicc".to_owned()));
}

#[test]
fn collations_probe_non_english_candidates_and_stop_after_success() {
    let mut successful_probes = 0;
    let values = supported_values_of("collation", |_, value, locale| {
        if value == "phonebk" && locale == "de" {
            successful_probes += 1;
            resolved(value)
        } else {
            None
        }
    })
    .unwrap();
    assert_eq!(values, ["phonebk"]);
    assert_eq!(successful_probes, 1);
    assert!(
        candidates(Key::Collation)
            .iter()
            .any(|candidate| candidate.value == "trad" && candidate.locale == "es")
    );
}

#[test]
fn currency_names_must_not_fall_back_to_the_code() {
    for text in ["USD 123", "123 USD", "USD", "USD123USD"] {
        let values = supported_values_of("currency", |_, value, _| {
            (value == "USD").then(|| Observation {
                resolved: None,
                formatted: Some(text.to_owned()),
            })
        })
        .unwrap();
        assert!(values.is_empty(), "{text}");
    }
    let values = supported_values_of("currency", |_, value, _| {
        ["USD", "CNX", "EUR"].contains(&value).then(|| Observation {
            resolved: None,
            formatted: Some("123 currency names".to_owned()),
        })
    })
    .unwrap();
    assert_eq!(values, ["CNX", "EUR", "USD"]);
}

#[test]
fn numbering_systems_exclude_candidates_that_fall_back_to_localized_digits() {
    let required = supported_values_of("numberingSystem", |_, _, _| None).unwrap();
    let values = supported_values_of("numberingSystem", |_, _, _| {
        Some(Observation {
            resolved: Some("arab".to_owned()),
            formatted: Some("١٢٣".to_owned()),
        })
    })
    .unwrap();
    assert!(required.iter().any(|system| system == "outlined"));
    assert_eq!(values, required);
    let values = supported_values_of("numberingSystem", |_, value, locale| {
        match (value, locale) {
            ("roman", "en") | ("jpan", "ja") | ("hant", "zh-Hant") | ("hebr", "he") => {
                resolved(value)
            }
            _ => None,
        }
    })
    .unwrap();
    let additional: Vec<_> = values
        .iter()
        .filter(|system| !required.contains(system))
        .map(String::as_str)
        .collect();
    assert_eq!(additional, ["hant", "hebr", "jpan", "roman"]);
}

#[test]
fn primary_time_zones_include_locations_and_utc_only() {
    let values = supported_values_of("timeZone", |_, value, _| {
        resolved(if ["Etc/UTC", "Etc/GMT"].contains(&value) {
            "UTC"
        } else {
            value
        })
    })
    .unwrap();
    for zone in ["America/New_York", "Europe/London", "Asia/Tokyo", "UTC"] {
        assert!(values.iter().any(|value| value == zone), "{zone}");
    }
    for excluded in [
        "Etc/UTC",
        "Etc/GMT",
        "Etc/GMT+1",
        "Etc/GMT+12",
        "Etc/GMT-1",
        "Etc/GMT-14",
        "CST6CDT",
        "EST5EDT",
        "MST7MDT",
        "PST8PDT",
    ] {
        assert!(!values.contains(&excluded.to_owned()), "{excluded}");
    }
}

#[test]
fn primary_time_zones_survive_older_formatter_aliases() {
    let values = supported_values_of("timeZone", |_, value, _| match value {
        "Asia/Kathmandu" => resolved("Asia/Katmandu"),
        "America/Edmonton" => resolved("America/Edmonton"),
        "Africa/Accra" => resolved("Africa/Abidjan"),
        _ => None,
    })
    .unwrap();
    assert_eq!(
        values,
        ["Africa/Accra", "America/Edmonton", "Asia/Kathmandu", "UTC"]
    );
    for alias in ["America/Yellowknife", "Asia/Katmandu", "Europe/Kiev"] {
        assert!(
            !candidates(Key::TimeZone)
                .iter()
                .any(|candidate| candidate.value == alias)
        );
    }
}

#[test]
fn callers_get_independent_owned_lists() {
    let mut first = supported_values_of("unit", |_, _, _| {
        panic!("unit enumeration consulted a formatter")
    })
    .unwrap();
    let second = supported_values_of("unit", |_, _, _| None).unwrap();
    assert_eq!(first, second);
    first.clear();
    assert!(!second.is_empty());
}
