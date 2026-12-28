use formatjs_intl_datetimeformat::{
    DateTimeValue,
    ffi::{
        DateTimeBytes, formatjs_datetime_bytes_free, formatjs_datetime_registry_create,
        formatjs_datetime_registry_destroy, formatjs_datetime_registry_info,
    },
    fields::{Components, NumericWidth, Width},
    registry::ResolutionOptions,
    selection::Options,
};
use formatjs_intl_datetimeformat_calendars::ffi::formatjs_datetime_calendar_load_compiled;
use std::ptr;

#[test]
fn compiled_calendars_are_available_to_datetimeformat() {
    unsafe {
        let mut registry = ptr::null_mut();
        assert_eq!(formatjs_datetime_registry_create(&mut registry), 0);
        assert_eq!(formatjs_datetime_calendar_load_compiled(registry), 0);
        let mut bytes = DateTimeBytes {
            data: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(formatjs_datetime_registry_info(registry, &mut bytes), 0);
        let info: serde_json::Value =
            serde_json::from_slice(std::slice::from_raw_parts(bytes.data, bytes.len)).unwrap();
        let calendars = info["calendars"].as_array().unwrap();
        assert_eq!(calendars.len(), 16);
        for calendar in ["chinese", "dangi", "hebrew", "islamic-umalqura"] {
            assert!(calendars.iter().any(|value| value == calendar));
        }
        formatjs_datetime_bytes_free(bytes);
        formatjs_datetime_registry_destroy(registry);
    }
}

#[test]
fn lazy_compiled_table_calendars_format_on_first_use() {
    unsafe {
        let mut registry = ptr::null_mut();
        assert_eq!(formatjs_datetime_registry_create(&mut registry), 0);
        assert_eq!(formatjs_datetime_calendar_load_compiled(registry), 0);
        let runtime = (&*registry).runtime();
        for calendar in ["chinese", "dangi", "islamic-umalqura", "hebrew"] {
            let construction = runtime.begin();
            let resolution = construction
                .resolve(
                    &["en-US".into()],
                    &ResolutionOptions {
                        calendar: Some(calendar.into()),
                        ..ResolutionOptions::default()
                    },
                )
                .unwrap();
            assert_eq!(resolution.calendar, calendar);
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
            let formatter = construction.finish(config, zone);
            let formatted = formatter
                .format(&DateTimeValue::Number(1_704_067_200_000.0))
                .unwrap();
            assert!(!formatted.is_empty(), "empty output for {calendar}");
        }
        formatjs_datetime_registry_destroy(registry);
    }
}

#[test]
fn month_day_time_ranges_across_years_show_the_calendar_year() {
    unsafe {
        let mut registry = ptr::null_mut();
        assert_eq!(formatjs_datetime_registry_create(&mut registry), 0);
        assert_eq!(formatjs_datetime_calendar_load_compiled(registry), 0);
        let runtime = (&*registry).runtime();
        // 2025-12-29T22:00Z to 2026-01-04T02:00Z
        let new_year = (1_767_045_600_000.0, 1_767_492_000_000.0);
        // 2025-09-20T22:00Z to 2025-09-26T02:00Z
        let rosh_hashanah = (1_758_405_600_000.0, 1_758_852_000_000.0);
        for (locale, (start, end), expected) in [
            (
                "en-u-ca-buddhist",
                new_year,
                "Dec 29, 2568 BE, 10:00\u{202f}PM\u{2009}–\u{2009}Jan 4, 2569 BE, 2:00\u{202f}AM",
            ),
            ("ja-u-ca-japanese", new_year, "R7/12/29 22:00～R8/1/4 2:00"),
            // yyyyMd and GyMd differ here, and ICU uses yyyyMd.
            (
                "ja-u-ca-buddhist",
                new_year,
                "BE2568/12/29 22:00～BE2569/1/4 2:00",
            ),
            // CLDR has yMMMd without an era, and ICU prefers it to yyyyMMMd.
            (
                "en-u-ca-hebrew",
                rosh_hashanah,
                "27 Elul 5785, 10:00\u{202f}PM\u{2009}–\u{2009}4 Tishri 5786, 2:00\u{202f}AM",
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
                        month: Some(Width::Short),
                        day: Some(NumericWidth::Numeric),
                        hour: Some(NumericWidth::Numeric),
                        minute: Some(NumericWidth::TwoDigit),
                        ..Components::default()
                    },
                )
                .unwrap()
                .select(&Options::default())
                .unwrap();
            let range = construction
                .finish(config, zone)
                .format_range(&DateTimeValue::Number(start), &DateTimeValue::Number(end));
            assert_eq!(range.unwrap(), expected, "{locale}");
        }
        formatjs_datetime_registry_destroy(registry);
    }
}
