use formatjs_intl_datetimeformat::{
    DateTimeValue,
    ffi::{
        DateTimeBytes, formatjs_datetime_bytes_free, formatjs_datetime_registry_create,
        formatjs_datetime_registry_destroy, formatjs_datetime_registry_info,
    },
    fields::{Components, NumericWidth},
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
                        month: Some(formatjs_intl_datetimeformat::fields::Width::Long),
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
