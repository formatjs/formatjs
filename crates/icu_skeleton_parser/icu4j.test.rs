use formatjs_icu_skeleton_parser::{NumberSkeletonToken, parse_number_skeleton};
use formatjs_intl_numberformat::{Options, registry::Registry};

#[test]
fn formats_number_skeletons_like_icu() {
    let mut registry = Registry::default();
    for pack in [
        include_str!(env!("FORMATJS_NUMBER_EN")),
        include_str!(env!("FORMATJS_NUMBER_DE")),
        include_str!(env!("FORMATJS_NUMBER_ES")),
        include_str!(env!("FORMATJS_NUMBER_FA")),
        include_str!(env!("FORMATJS_NUMBER_FR")),
        include_str!(env!("FORMATJS_NUMBER_JA")),
        include_str!(env!("FORMATJS_NUMBER_RU")),
        include_str!(env!("FORMATJS_NUMBER_SV")),
        include_str!(env!("FORMATJS_NUMBER_ZH")),
    ] {
        registry.add_locale_data(pack).unwrap();
    }
    let mut mismatches = Vec::new();
    let mut count = 0;
    for row in include_str!(env!("NUMBER_SKELETON_FIXTURES"))
        .lines()
        .skip(1)
    {
        let [locale, skeleton, value, expected] =
            row.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let tokens = NumberSkeletonToken::parse_from_string(skeleton).unwrap();
        let parsed = parse_number_skeleton(&tokens).unwrap();
        let options: Options =
            serde_json::from_value(serde_json::to_value(parsed).unwrap()).unwrap();
        let actual = registry
            .create(&[locale.into()], &options)
            .unwrap()
            .format(value)
            .unwrap();
        count += 1;
        if actual != expected {
            mismatches.push(format!(
                "{locale} {skeleton} {value}: ICU={expected}; Rust={actual}"
            ));
        }
    }
    assert_eq!(count, 2864);
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
