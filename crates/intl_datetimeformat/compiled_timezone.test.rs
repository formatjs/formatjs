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
        fields::{Components, NumericWidth, Width},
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
}
