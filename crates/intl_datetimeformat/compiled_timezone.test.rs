use formatjs_intl_datetimeformat::{
    Runtime,
    timezone::{TimeZoneOffset, TimeZoneRegistry},
};

#[test]
fn compiled_timezones_resolve_and_compute_offsets_without_json_load() {
    let registry = TimeZoneRegistry::with_compiled_data();

    let ny = registry.resolve("America/New_York").unwrap();
    assert_eq!(ny.identifier(), "America/New_York");

    // 2024-01-15T12:00:00Z -> EST (-05:00, not DST)
    let winter = 1_705_320_000_000_000_000i128;
    assert_eq!(
        registry.offset_at(&ny, winter),
        TimeZoneOffset {
            seconds: -18_000,
            in_dst: false,
        }
    );

    // 2024-07-15T12:00:00Z -> EDT (-04:00, DST)
    let summer = 1_721_044_800_000_000_000i128;
    assert_eq!(
        registry.offset_at(&ny, summer),
        TimeZoneOffset {
            seconds: -14_400,
            in_dst: true,
        }
    );

    // Distant future (2500-07-15T12:00:00Z) exercises static FutureRule.
    let future_summer = 16_742_116_800_000_000_000i128;
    assert_eq!(
        registry.offset_at(&ny, future_summer),
        TimeZoneOffset {
            seconds: -14_400,
            in_dst: true,
        }
    );

    // Alias resolves through compiled table.
    let eastern = registry.resolve("US/Eastern").unwrap();
    assert_eq!(eastern.identifier(), "US/Eastern");
    assert_eq!(registry.offset_at(&eastern, summer).seconds, -14_400);

    // Runtime::with_compiled_data exposes compiled IANA zones immediately.
    let runtime = Runtime::with_compiled_data();
    runtime
        .time_zones()
        .set_default_time_zone(Some("Asia/Tokyo"))
        .unwrap();
    assert_eq!(
        runtime.time_zones().default_time_zone().identifier(),
        "Asia/Tokyo"
    );
}

#[test]
fn load_json_overrides_compiled_timezones() {
    let registry = TimeZoneRegistry::with_compiled_data();
    assert!(registry.resolve("America/New_York").is_ok());

    // Replacing with a minimal pack drops unmentioned zones, matching __addTZData.
    registry
        .load_json(r#"{"abbrvs":"UTC","offsets":"0","zones":["Etc/UTC|,0,0,0"]}"#)
        .unwrap();
    assert!(registry.resolve("America/New_York").is_err());
    assert!(registry.resolve("UTC").is_ok());
}

#[test]
fn compiled_locale_lazy_timezone_names_and_non_gregory_calendar_format() {
    use formatjs_intl_datetimeformat::{
        DateTimeValue,
        fields::{Components, NumericWidth, Width, ZoneWidth},
        registry::ResolutionOptions,
        selection::Options,
    };

    let runtime = Runtime::with_compiled_data();
    let winter_ms = 1_705_320_000_000.0; // 2024-01-15T12:00:00Z

    // Formatting with timeZoneName lazily decodes the timezone table on demand.
    let construction = runtime.begin();
    let resolution = construction
        .resolve(&["en-US".into()], &ResolutionOptions::default())
        .unwrap();
    let zone = construction.time_zone(Some("America/New_York")).unwrap();
    let config = construction
        .capture(
            resolution,
            Components {
                year: Some(NumericWidth::Numeric),
                month: Some(Width::Short),
                day: Some(NumericWidth::Numeric),
                time_zone_name: Some(ZoneWidth::Long),
                ..Components::default()
            },
        )
        .unwrap()
        .select(&Options::default())
        .unwrap();
    let formatted = construction
        .finish(config, zone)
        .format(&DateTimeValue::Number(winter_ms))
        .unwrap();
    assert!(
        formatted.contains("Eastern Standard Time"),
        "expected Eastern Standard Time in {formatted:?}"
    );

    // Formatting with a non-gregory calendar lazily decodes that calendar's formats/data.
    let construction = runtime.begin();
    let resolution = construction
        .resolve(
            &["en-US".into()],
            &ResolutionOptions {
                calendar: Some("japanese".into()),
                ..ResolutionOptions::default()
            },
        )
        .unwrap();
    let zone = construction.time_zone(Some("UTC")).unwrap();
    let config = construction
        .capture(
            resolution,
            Components {
                year: Some(NumericWidth::Numeric),
                month: Some(Width::Long),
                day: Some(NumericWidth::Numeric),
                ..Components::default()
            },
        )
        .unwrap()
        .select(&Options::default())
        .unwrap();
    let jp_formatted = construction
        .finish(config, zone)
        .format(&DateTimeValue::Number(winter_ms))
        .unwrap();
    assert!(
        jp_formatted.contains("January"),
        "expected January in {jp_formatted:?}"
    );
}

#[test]
fn compiled_locale_lazy_range_hydration_formats_ranges() {
    use formatjs_intl_datetimeformat::{
        DateTimeValue, Runtime,
        fields::{Components, NumericWidth, Width, ZoneWidth},
        registry::ResolutionOptions,
        selection::Options,
    };

    let runtime = Runtime::with_compiled_data();
    let start_ms = 1_705_320_000_000.0; // 2024-01-15T12:00:00Z
    let end_ms = 1_705_492_800_000.0; // 2024-01-17T12:00:00Z

    // Component skeleton formatRange hydrates ranges lazily on demand.
    let construction = runtime.begin();
    let resolution = construction
        .resolve(&["en-GB".into()], &ResolutionOptions::default())
        .unwrap();
    let zone = construction.time_zone(Some("UTC")).unwrap();
    let config = construction
        .capture(
            resolution,
            Components {
                year: Some(NumericWidth::Numeric),
                month: Some(Width::Long),
                day: Some(NumericWidth::Numeric),
                ..Components::default()
            },
        )
        .unwrap()
        .select(&Options::default())
        .unwrap();
    let dtf = construction.finish(config, zone);
    let range = dtf
        .format_range(
            &DateTimeValue::Number(start_ms),
            &DateTimeValue::Number(end_ms),
        )
        .unwrap();
    assert!(range.contains("15"), "expected 15 in {range:?}");
    assert!(range.contains("17"), "expected 17 in {range:?}");

    // Combined dateStyle + timeStyle formatRange hydrates combined intervals lazily.
    let construction = runtime.begin();
    let resolution = construction
        .resolve(&["en-US".into()], &ResolutionOptions::default())
        .unwrap();
    let zone = construction.time_zone(Some("UTC")).unwrap();
    let config = construction
        .capture(resolution, Components::default())
        .unwrap()
        .select(&Options {
            date_style: Some("medium".into()),
            time_style: Some("short".into()),
            ..Options::default()
        })
        .unwrap();
    let dtf = construction.finish(config, zone);
    let styled_range = dtf
        .format_range(
            &DateTimeValue::Number(start_ms),
            &DateTimeValue::Number(start_ms + 3_600_000.0),
        )
        .unwrap();
    assert!(
        styled_range.contains("12:00") && styled_range.contains("1:00"),
        "expected time range in {styled_range:?}"
    );

    // Parent-chain locale (en-GB -> en) lazily hydrates interval formats,
    // timezone names, and number data on demand.
    let construction = runtime.begin();
    let resolution = construction
        .resolve(&["en-GB".into()], &ResolutionOptions::default())
        .unwrap();
    let zone = construction.time_zone(Some("Europe/London")).unwrap();
    let config = construction
        .capture(
            resolution,
            Components {
                year: Some(NumericWidth::Numeric),
                month: Some(Width::Long),
                day: Some(NumericWidth::Numeric),
                time_zone_name: Some(ZoneWidth::Long),
                ..Components::default()
            },
        )
        .unwrap()
        .select(&Options::default())
        .unwrap();
    let dtf = construction.finish(config, zone);
    let zoned_range = dtf
        .format_range(
            &DateTimeValue::Number(start_ms),
            &DateTimeValue::Number(end_ms),
        )
        .unwrap();
    assert!(
        zoned_range.contains("15 January 2024")
            && zoned_range.contains("17 January 2024")
            && zoned_range.contains("Greenwich Mean Time"),
        "expected zoned range and Greenwich Mean Time in {zoned_range:?}"
    );
}

#[test]
fn format_matches_format_to_parts_across_zones_and_numbering_systems() {
    use formatjs_intl_datetimeformat::{
        DateTimeValue, Runtime,
        fields::{Components, FractionalDigits, NumericWidth, Width, ZoneWidth},
        registry::ResolutionOptions,
        selection::Options,
    };

    let runtime = Runtime::with_compiled_data();
    let check = |locale: &str, tz: &str, components: Components, opts: Options, ms: f64| {
        let c = runtime.begin();
        let r = c
            .resolve(&[locale.into()], &ResolutionOptions::default())
            .unwrap();
        let z = c.time_zone(Some(tz)).unwrap();
        let cfg = c.capture(r, components).unwrap().select(&opts).unwrap();
        let dtf = c.finish(cfg, z);
        let direct = dtf.format(&DateTimeValue::Number(ms)).unwrap();
        let from_parts: String = dtf
            .format_to_parts(&DateTimeValue::Number(ms))
            .unwrap()
            .into_iter()
            .map(|p| p.value)
            .collect();
        assert_eq!(direct, from_parts, "locale={locale} tz={tz} ms={ms}");
    };

    let full = Components {
        year: Some(NumericWidth::Numeric),
        month: Some(Width::Numeric),
        day: Some(NumericWidth::TwoDigit),
        hour: Some(NumericWidth::TwoDigit),
        minute: Some(NumericWidth::TwoDigit),
        second: Some(NumericWidth::TwoDigit),
        fractional_second_digits: Some(FractionalDigits::try_from(3).unwrap()),
        time_zone_name: Some(ZoneWidth::Short),
        ..Components::default()
    };

    let winter_ms = 1_705_326_312_045.0;
    let summer_ms = 1_721_005_542_678.0;
    let bce_ms = -65_000_000_000_000.0; // negative year

    for ms in [winter_ms, summer_ms, bce_ms] {
        for tz in ["UTC", "America/New_York", "america/new_york", "+05:30"] {
            check("en-US", tz, full, Options::default(), ms);
            check("ar-EG-u-nu-arab", tz, full, Options::default(), ms);
            check(
                "en-US",
                tz,
                Components::default(),
                Options {
                    date_style: Some("full".into()),
                    time_style: Some("long".into()),
                    ..Options::default()
                },
                ms,
            );
        }
    }
}
