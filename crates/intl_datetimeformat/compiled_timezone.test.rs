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

#[test]
fn cldr_metazone_dst_overrides_for_permanent_and_negative_dst_timezones() {
    use formatjs_intl_datetimeformat::{
        DateTimeValue,
        fields::{Components, ZoneWidth},
        registry::ResolutionOptions,
        render::PartKind,
        selection::Options,
    };

    let runtime = Runtime::with_compiled_data();
    let tz_name = |locale: &str, tz: &str, width: ZoneWidth, ms: f64| -> String {
        let c = runtime.begin();
        let r = c
            .resolve(&[locale.into()], &ResolutionOptions::default())
            .unwrap();
        let z = c.time_zone(Some(tz)).unwrap();
        let cfg = c
            .capture(
                r,
                Components {
                    time_zone_name: Some(width),
                    ..Components::default()
                },
            )
            .unwrap()
            .select(&Options::default())
            .unwrap();
        c.finish(cfg, z)
            .format_to_parts(&DateTimeValue::Number(ms))
            .unwrap()
            .into_iter()
            .find(|p| p.kind == PartKind::TimeZoneName)
            .unwrap()
            .value
    };

    let canadian_dates = [
        (1_768_500_000_000.0, false), // 2026-01-15T18:00:00Z
        (1_784_138_400_000.0, true),  // 2026-07-15T18:00:00Z
        (1_793_642_400_000.0, true),  // 2026-11-02T18:00:00Z
        (1_797_616_800_000.0, true),  // 2026-12-18T18:00:00Z
        (1_800_036_000_000.0, true),  // 2027-01-15T18:00:00Z
        (1_815_674_400_000.0, true),  // 2027-07-15T18:00:00Z
    ];

    let canadian_zones = [
        (
            "America/Vancouver",
            ["PST", "PDT"],
            ["Pacific Standard Time", "Pacific Daylight Time"],
            ["HNP", "HAP"],
            ["heure normale du Pacifique", "heure avancée du Pacifique"],
        ),
        (
            "Canada/Pacific",
            ["PST", "PDT"],
            ["Pacific Standard Time", "Pacific Daylight Time"],
            ["HNP", "HAP"],
            ["heure normale du Pacifique", "heure avancée du Pacifique"],
        ),
        (
            "America/Edmonton",
            ["MST", "MDT"],
            ["Mountain Standard Time", "Mountain Daylight Time"],
            ["HNR", "HAR"],
            ["heure normale des Rocheuses", "heure avancée des Rocheuses"],
        ),
        (
            "Canada/Mountain",
            ["MST", "MDT"],
            ["Mountain Standard Time", "Mountain Daylight Time"],
            ["HNR", "HAR"],
            ["heure normale des Rocheuses", "heure avancée des Rocheuses"],
        ),
        (
            "America/Inuvik",
            ["MST", "MDT"],
            ["Mountain Standard Time", "Mountain Daylight Time"],
            ["HNR", "HAR"],
            ["heure normale des Rocheuses", "heure avancée des Rocheuses"],
        ),
        (
            "America/Winnipeg",
            ["CST", "CDT"],
            ["Central Standard Time", "Central Daylight Time"],
            ["HNC", "HAC"],
            ["heure normale du Centre", "heure avancée du Centre"],
        ),
        (
            "Canada/Central",
            ["CST", "CDT"],
            ["Central Standard Time", "Central Daylight Time"],
            ["HNC", "HAC"],
            ["heure normale du Centre", "heure avancée du Centre"],
        ),
    ];

    for (zone, en_short, en_long, fr_short, fr_long) in canadian_zones {
        for (ms, is_dst) in canadian_dates {
            let idx = usize::from(is_dst);
            assert_eq!(tz_name("en-US", zone, ZoneWidth::Short, ms), en_short[idx]);
            assert_eq!(tz_name("en-US", zone, ZoneWidth::Long, ms), en_long[idx]);
            assert_eq!(tz_name("fr-CA", zone, ZoneWidth::Short, ms), fr_short[idx]);
            assert_eq!(tz_name("fr-CA", zone, ZoneWidth::Long, ms), fr_long[idx]);
        }
    }

    for zone in ["America/Punta_Arenas", "America/Coyhaique"] {
        for ms in [
            1_768_500_000_000.0,
            1_784_138_400_000.0,
            1_797_616_800_000.0,
            1_815_674_400_000.0,
        ] {
            assert_eq!(
                tz_name("en-US", zone, ZoneWidth::Long, ms),
                "Chile Summer Time"
            );
        }
    }

    for zone in ["Europe/Dublin", "Eire"] {
        assert_eq!(
            tz_name("en-US", zone, ZoneWidth::Short, 1_768_478_400_000.0),
            "GMT+0"
        );
        assert_eq!(
            tz_name("en-US", zone, ZoneWidth::Long, 1_768_478_400_000.0),
            "Greenwich Mean Time"
        );
        assert_eq!(
            tz_name("en-US", zone, ZoneWidth::Short, 1_784_116_800_000.0),
            "GMT+1"
        );
        assert_eq!(
            tz_name("en-US", zone, ZoneWidth::Long, 1_784_116_800_000.0),
            "Irish Standard Time"
        );
    }

    for zone in ["America/Whitehorse", "America/Dawson"] {
        for ms in [1_768_500_000_000.0, 1_797_616_800_000.0] {
            assert_eq!(tz_name("en-US", zone, ZoneWidth::Short, ms), "GMT-7");
            assert_eq!(tz_name("en-US", zone, ZoneWidth::Long, ms), "Yukon Time");
        }
    }

    // Bounded override (Africa/Windhoek) ends at 2017-10-23T22:00:00Z.
    let registry = TimeZoneRegistry::with_compiled_data();
    let windhoek = registry.resolve("Africa/Windhoek").unwrap();
    assert_eq!(
        registry.offset_at(&windhoek, 1_508_795_999_000_000_000i128),
        TimeZoneOffset {
            seconds: 7_200,
            in_dst: true,
        }
    );
    assert_eq!(
        registry.offset_at(&windhoek, 1_508_796_000_000_000_000i128),
        TimeZoneOffset {
            seconds: 7_200,
            in_dst: false,
        }
    );
}

#[test]
fn requested_two_digit_year_is_kept_in_ranges() {
    use formatjs_intl_datetimeformat::{
        DateTimeValue,
        fields::{Components, NumericWidth, Width},
        registry::ResolutionOptions,
        selection::Options,
    };

    let runtime = Runtime::with_compiled_data();
    for (locale, same_month, cross_year) in [
        (
            "en",
            "Jun 20\u{2009}–\u{2009}27, 26",
            "Dec 29, 25\u{2009}–\u{2009}Jan 4, 26",
        ),
        ("nl", "20–27 jun 26", "29 dec 25\u{2009}–\u{2009}4 jan 26"),
        ("zh-Hans", "26/6/20 – 26/6/27", "25/12/29 – 26/1/4"),
    ] {
        let construction = runtime.begin();
        let resolution = construction
            .resolve(&[locale.into()], &ResolutionOptions::default())
            .unwrap();
        let zone = construction.time_zone(Some("UTC")).unwrap();
        let config = construction
            .capture(
                resolution,
                Components {
                    year: Some(NumericWidth::TwoDigit),
                    month: Some(Width::Short),
                    day: Some(NumericWidth::Numeric),
                    ..Components::default()
                },
            )
            .unwrap()
            .select(&Options::default())
            .unwrap();
        let dtf = construction.finish(config, zone);
        let range = |start, end| {
            dtf.format_range(&DateTimeValue::Number(start), &DateTimeValue::Number(end))
                .unwrap()
        };
        // 2026-06-20 to 2026-06-27
        assert_eq!(range(1_781_913_600_000.0, 1_782_518_400_000.0), same_month);
        // 2025-12-29 to 2026-01-04
        assert_eq!(range(1_766_966_400_000.0, 1_767_484_800_000.0), cross_year);
    }
}

#[test]
fn month_day_ranges_across_years_show_the_year() {
    use formatjs_intl_datetimeformat::{
        DateTimeValue,
        fields::{Components, NumericWidth, TextWidth, Width},
        registry::ResolutionOptions,
        selection::Options,
    };

    let runtime = Runtime::with_compiled_data();
    let month_day = Components {
        month: Some(Width::Short),
        day: Some(NumericWidth::Numeric),
        ..Components::default()
    };
    let with_time = Components {
        hour: Some(NumericWidth::TwoDigit),
        minute: Some(NumericWidth::TwoDigit),
        hour12: Some(false),
        ..month_day
    };
    let long_month = |components: Components| Components {
        month: Some(Width::Long),
        ..components
    };
    for (locale, components, expected) in [
        ("en", month_day, "Dec 29, 2025\u{2009}–\u{2009}Jan 4, 2026"),
        // CLDR has no yMMMMd interval in en.
        (
            "en",
            long_month(month_day),
            "December 29, 2025\u{2009}–\u{2009}January 4, 2026",
        ),
        (
            "ru",
            Components {
                weekday: Some(TextWidth::Long),
                ..long_month(month_day)
            },
            "понедельник, 29 декабря 2025\u{202f}г. — воскресенье, 4 января 2026\u{202f}г.",
        ),
        (
            "ru",
            Components {
                month: Some(Width::Numeric),
                weekday: Some(TextWidth::Long),
                ..with_time
            },
            "понедельник, 29.12.2025, 22:00 — воскресенье, 04.01.2026, 02:00",
        ),
        // CLDR has MMdd but no yMMdd in pt.
        (
            "pt",
            Components {
                month: Some(Width::Numeric),
                ..with_time
            },
            "29/12/2025, 22:00\u{2009}–\u{2009}04/01/2026, 02:00",
        ),
        ("nl", month_day, "29 dec 2025\u{2009}–\u{2009}4 jan 2026"),
        ("zh-Hans", month_day, "2025/12/29 – 2026/1/4"),
        (
            "en",
            with_time,
            "Dec 29, 2025, 22:00\u{2009}–\u{2009}Jan 4, 2026, 02:00",
        ),
        (
            "nl",
            with_time,
            "29 dec 2025, 22:00\u{2009}–\u{2009}4 jan 2026, 02:00",
        ),
        ("zh-Hans", with_time, "2025/12/29 22:00 – 2026/1/4 02:00"),
        // ICU has no intervals with seconds and repeats the pattern without a year.
        (
            "en",
            Components {
                second: Some(NumericWidth::TwoDigit),
                ..with_time
            },
            "Dec 29, 22:00:00\u{2009}–\u{2009}Jan 4, 02:00:00",
        ),
        (
            "en",
            Components {
                year: Some(NumericWidth::Numeric),
                ..with_time
            },
            "Dec 29, 2025, 22:00\u{2009}–\u{2009}Jan 4, 2026, 02:00",
        ),
    ] {
        let construction = runtime.begin();
        let resolution = construction
            .resolve(&[locale.into()], &ResolutionOptions::default())
            .unwrap();
        let zone = construction.time_zone(Some("UTC")).unwrap();
        let config = construction
            .capture(resolution, components)
            .unwrap()
            .select(&Options::default())
            .unwrap();
        // 2025-12-29T22:00Z to 2026-01-04T02:00Z
        let range = construction.finish(config, zone).format_range(
            &DateTimeValue::Number(1_767_045_600_000.0),
            &DateTimeValue::Number(1_767_492_000_000.0),
        );
        assert_eq!(range.unwrap(), expected, "{locale}");
    }
}

#[test]
fn requested_date_widths_are_kept_in_ranges_with_a_time() {
    use formatjs_intl_datetimeformat::{
        DateTimeValue,
        fields::{Components, NumericWidth, Width},
        registry::ResolutionOptions,
        selection::Options,
    };

    let runtime = Runtime::with_compiled_data();
    for (locale, second, same_day, cross_month) in [
        (
            "en",
            None,
            "01/05/2026, 9:00\u{2009}–\u{2009}10:00\u{202f}AM",
            "01/05/2026, 9:00\u{202f}AM\u{2009}–\u{2009}02/08/2026, 9:00\u{202f}AM",
        ),
        // With seconds ICU has no intervals and writes a shared date without 2-digit widths.
        (
            "en",
            Some(NumericWidth::TwoDigit),
            "1/5/2026, 9:00:00\u{202f}AM\u{2009}–\u{2009}10:00:00\u{202f}AM",
            "01/05/2026, 9:00:00\u{202f}AM\u{2009}–\u{2009}02/08/2026, 9:00:00\u{202f}AM",
        ),
        // The closest cs interval date is dd.MM.yy.
        (
            "cs",
            None,
            "05.01.2026 9:00–10:00",
            "05.01.2026 9:00\u{2009}–\u{2009}08.02.2026 9:00",
        ),
        (
            "zh-Hans",
            None,
            "2026/01/05 09:00–10:00",
            "2026/01/05 09:00 – 2026/02/08 09:00",
        ),
    ] {
        let construction = runtime.begin();
        let resolution = construction
            .resolve(&[locale.into()], &ResolutionOptions::default())
            .unwrap();
        let zone = construction.time_zone(Some("UTC")).unwrap();
        let config = construction
            .capture(
                resolution,
                Components {
                    year: Some(NumericWidth::Numeric),
                    month: Some(Width::TwoDigit),
                    day: Some(NumericWidth::TwoDigit),
                    hour: Some(NumericWidth::TwoDigit),
                    minute: Some(NumericWidth::TwoDigit),
                    second,
                    ..Components::default()
                },
            )
            .unwrap()
            .select(&Options::default())
            .unwrap();
        let dtf = construction.finish(config, zone);
        let range = |start, end| {
            dtf.format_range(&DateTimeValue::Number(start), &DateTimeValue::Number(end))
                .unwrap()
        };
        // 2026-01-05T09:00Z to 2026-01-05T10:00Z
        assert_eq!(range(1_767_603_600_000.0, 1_767_607_200_000.0), same_day);
        // 2026-01-05T09:00Z to 2026-02-08T09:00Z
        assert_eq!(range(1_767_603_600_000.0, 1_770_541_200_000.0), cross_month);
    }
}

#[test]
fn range_widths_for_date_style_short_parts_numeric_md_and_long_era() {
    use formatjs_intl_datetimeformat::{
        DateTimeValue,
        fields::{Components, NumericWidth, TextWidth, Width},
        pattern::Source,
        registry::ResolutionOptions,
        render::{Part, PartKind},
        selection::Options,
    };

    let runtime = Runtime::with_compiled_data();
    let make = |locale: &str, components: Components, options: Options| {
        let construction = runtime.begin();
        let resolution = construction
            .resolve(&[locale.into()], &ResolutionOptions::default())
            .unwrap();
        let zone = construction.time_zone(Some("UTC")).unwrap();
        let config = construction
            .capture(resolution, components)
            .unwrap()
            .select(&options)
            .unwrap();
        construction.finish(config, zone)
    };

    // formatRangeToParts with year: 2-digit
    let yy = make(
        "en",
        Components {
            year: Some(NumericWidth::TwoDigit),
            month: Some(Width::Short),
            day: Some(NumericWidth::Numeric),
            ..Components::default()
        },
        Options::default(),
    );
    let parts = yy
        .format_range_to_parts(
            &DateTimeValue::Number(1_781_913_600_000.0), // 2026-06-20
            &DateTimeValue::Number(1_782_518_400_000.0), // 2026-06-27
        )
        .unwrap();
    assert_eq!(
        parts,
        vec![
            Part {
                kind: PartKind::Month,
                value: "Jun".into(),
                source: Some(Source::Shared),
            },
            Part {
                kind: PartKind::Literal,
                value: " ".into(),
                source: Some(Source::Shared),
            },
            Part {
                kind: PartKind::Day,
                value: "20".into(),
                source: Some(Source::StartRange),
            },
            Part {
                kind: PartKind::Literal,
                value: "\u{2009}–\u{2009}".into(),
                source: Some(Source::Shared),
            },
            Part {
                kind: PartKind::Day,
                value: "27".into(),
                source: Some(Source::EndRange),
            },
            Part {
                kind: PartKind::Literal,
                value: ", ".into(),
                source: Some(Source::Shared),
            },
            Part {
                kind: PartKind::Year,
                value: "26".into(),
                source: Some(Source::Shared),
            },
        ]
    );

    // dateStyle: short (2026-06-05 to 2026-06-09)
    let short_style = make(
        "en",
        Components::default(),
        Options {
            date_style: Some("short".into()),
            ..Options::default()
        },
    );
    assert_eq!(
        short_style
            .format_range(
                &DateTimeValue::Number(1_780_617_600_000.0),
                &DateTimeValue::Number(1_780_963_200_000.0),
            )
            .unwrap(),
        "6/5/26\u{2009}–\u{2009}6/9/26"
    );

    // month: 2-digit / day: 2-digit stay unexpanded in en ranges
    let padded_md = make(
        "en",
        Components {
            year: Some(NumericWidth::Numeric),
            month: Some(Width::TwoDigit),
            day: Some(NumericWidth::TwoDigit),
            ..Components::default()
        },
        Options::default(),
    );
    assert_eq!(
        padded_md
            .format_range(
                &DateTimeValue::Number(1_780_617_600_000.0),
                &DateTimeValue::Number(1_780_963_200_000.0),
            )
            .unwrap(),
        "6/5/2026\u{2009}–\u{2009}6/9/2026"
    );

    // era: long expands short era to long
    let en_long_era = make(
        "en",
        Components {
            era: Some(TextWidth::Long),
            year: Some(NumericWidth::Numeric),
            month: Some(Width::Short),
            day: Some(NumericWidth::Numeric),
            ..Components::default()
        },
        Options::default(),
    );
    assert_eq!(
        en_long_era
            .format_range(
                &DateTimeValue::Number(1_781_913_600_000.0),
                &DateTimeValue::Number(1_782_518_400_000.0),
            )
            .unwrap(),
        "Jun 20\u{2009}–\u{2009}27, 2026 Anno Domini"
    );

    // era: long must not overwrite narrow GGGGG interval era in nl or af
    for (locale, expected) in [
        ("nl", "20-6-2026\u{2009}–\u{2009}27-6-2026 n.C."),
        ("af", "2026-6-20\u{2009}–\u{2009}2026-6-27 n.C."),
    ] {
        let dtf = make(
            locale,
            Components {
                era: Some(TextWidth::Long),
                year: Some(NumericWidth::Numeric),
                month: Some(Width::Numeric),
                day: Some(NumericWidth::Numeric),
                ..Components::default()
            },
            Options::default(),
        );
        assert_eq!(
            dtf.format_range(
                &DateTimeValue::Number(1_781_913_600_000.0),
                &DateTimeValue::Number(1_782_518_400_000.0),
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn long_month_and_weekday_keep_date_literals_and_time_connectors() {
    use formatjs_intl_datetimeformat::{
        DateTimeValue, Runtime,
        fields::{Components, NumericWidth, TextWidth, Width, ZoneWidth},
        registry::ResolutionOptions,
        selection::Options,
    };

    let runtime = Runtime::with_compiled_data();
    let date = Components {
        weekday: Some(TextWidth::Long),
        month: Some(Width::Long),
        day: Some(NumericWidth::Numeric),
        ..Components::default()
    };
    let date_with_year = Components {
        year: Some(NumericWidth::Numeric),
        ..date
    };
    let date_with_era = Components {
        era: Some(TextWidth::Short),
        ..date_with_year
    };
    let date_time = Components {
        hour: Some(NumericWidth::TwoDigit),
        minute: Some(NumericWidth::TwoDigit),
        ..date_with_year
    };
    let date_time_with_era = Components {
        era: Some(TextWidth::Short),
        ..date_time
    };
    let date_minute = Components {
        minute: Some(NumericWidth::Numeric),
        ..date_with_year
    };
    let date_minute_with_era = Components {
        era: Some(TextWidth::Short),
        ..date_minute
    };
    let date_zone = Components {
        time_zone_name: Some(ZoneWidth::Short),
        ..date_with_year
    };
    let date_zone_with_era = Components {
        era: Some(TextWidth::Short),
        ..date_zone
    };
    for (locale, calendar, components, hour_cycle, expected) in [
        ("ja", None, date_with_year, None, "2023年7月4日火曜日"),
        ("ja", None, date, None, "7月4日火曜日"),
        ("ja", None, date_with_era, None, "西暦2023年7月4日火曜日"),
        (
            "ja",
            None,
            date_time,
            Some("h23"),
            "2023年7月4日火曜日 12:30",
        ),
        ("ja", None, date_minute, None, "2023年7月4日火曜日 12:30"),
        ("ja", None, date_zone, None, "2023年7月4日火曜日 UTC"),
        ("ko", None, date, None, "7월 4일 화요일"),
        ("ko", None, date_with_era, None, "AD 2023년 7월 4일 화요일"),
        (
            "ko",
            None,
            date_time,
            Some("h23"),
            "2023년 7월 4일 화요일 12:30",
        ),
        (
            "ko",
            None,
            date_minute,
            None,
            "2023년 7월 4일 화요일 오후 12:30",
        ),
        ("ko", None, date_zone, None, "2023년 7월 4일 화요일 UTC"),
        (
            "en-US",
            None,
            date_time_with_era,
            Some("h23"),
            "Tuesday, July 4, 2023 AD at 12:30",
        ),
        (
            "en-US",
            None,
            date_minute_with_era,
            None,
            "Tuesday, July 4, 2023 AD at 12:30\u{202f}PM",
        ),
        (
            "en-US",
            None,
            date_zone_with_era,
            None,
            "Tuesday, July 4, 2023 AD at UTC",
        ),
        (
            "en-GB",
            None,
            date_time_with_era,
            Some("h23"),
            "Tuesday, 4 July 2023 AD at 12:30",
        ),
        (
            "en-GB",
            None,
            date_minute_with_era,
            None,
            "Tuesday, 4 July 2023 AD at 12:30",
        ),
        (
            "en-GB",
            None,
            date_zone_with_era,
            None,
            "Tuesday, 4 July 2023 AD at UTC",
        ),
        (
            "hi-Latn",
            None,
            date_time,
            Some("h23"),
            "Mangalwaar, 4 July 2023, 12:30 par",
        ),
        (
            "hi-Latn",
            None,
            date_minute,
            None,
            "Mangalwaar, 4 July 2023, 12:30\u{202f}PM par",
        ),
        (
            "hi-Latn",
            None,
            date_zone,
            None,
            "Mangalwaar, 4 July 2023, UTC par",
        ),
        (
            "th",
            Some("gregory"),
            date_time,
            Some("h23"),
            "วันอังคารที่ 4 กรกฎาคม 2023 เวลา 12:30 น.",
        ),
        (
            "th",
            Some("gregory"),
            date_minute,
            None,
            "วันอังคารที่ 4 กรกฎาคม 2023 เวลา 12:30",
        ),
        (
            "pt-PT",
            None,
            date_with_year,
            None,
            "terça-feira, 4 de julho de 2023",
        ),
        (
            "pt-PT",
            None,
            date_with_era,
            None,
            "terça-feira, 4 de julho de 2023 d.C.",
        ),
        (
            "pt-PT",
            None,
            date_time,
            Some("h23"),
            "terça-feira, 4 de julho de 2023 às 12:30",
        ),
        (
            "pt-PT",
            None,
            date_time_with_era,
            Some("h23"),
            "terça-feira, 4 de julho de 2023 d.C. às 12:30",
        ),
    ] {
        let construction = runtime.begin();
        let resolution = construction
            .resolve(
                &[locale.into()],
                &ResolutionOptions {
                    calendar: calendar.map(str::to_owned),
                    hour_cycle: hour_cycle.map(str::to_owned),
                    ..ResolutionOptions::default()
                },
            )
            .unwrap();
        let zone = construction.time_zone(Some("UTC")).unwrap();
        let config = construction
            .capture(resolution, components)
            .unwrap()
            .select(&Options::default())
            .unwrap();
        let formatted = construction
            .finish(config, zone)
            .format(&DateTimeValue::Number(1_688_473_800_000.0)) // 2023-07-04T12:30:00Z
            .unwrap();
        assert_eq!(formatted, expected, "{locale}");
    }
}

#[test]
fn plain_date_time_preserves_at_time_connector_when_styles_strip_time_zone_name() {
    use formatjs_intl_datetimeformat::{
        DateTimeValue,
        fields::Components,
        registry::ResolutionOptions,
        selection::{Kind, Options},
    };

    let runtime = Runtime::with_compiled_data();
    let construction = runtime.begin();
    let resolution = construction
        .resolve(&["en-US".into()], &ResolutionOptions::default())
        .unwrap();
    let zone = construction.time_zone(Some("UTC")).unwrap();
    let config = construction
        .capture(resolution, Components::default())
        .unwrap()
        .select(&Options {
            date_style: Some("full".into()),
            time_style: Some("long".into()),
            ..Options::default()
        })
        .unwrap();
    let formatted = construction
        .finish(config, zone)
        .format(&DateTimeValue::Temporal {
            kind: Kind::PlainDateTime,
            calendar: Some("iso8601".into()),
            epoch_nanoseconds: 1_688_473_800_000_000_000i128, // 2023-07-04T12:30:00
        })
        .unwrap();
    assert_eq!(formatted, "Tuesday, July 4, 2023 at 12:30:00\u{202f}PM");
}
