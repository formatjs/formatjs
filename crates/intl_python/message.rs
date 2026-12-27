//! Formats message arguments with the same formatters as `format_number`, `format_date`,
//! `format_time`, and `format_plural`.

use crate::format;
use formatjs_icu_messageformat::{
    DateTimeFormatOptions, DateTimeKind, DateTimeValue, Error, ErrorCode,
    ExtendedNumberFormatOptions, Formatters, Locale, NumericValue, Options, PluralCategory,
    PluralType, Result,
};
use formatjs_intl_datetimeformat::{DateTimeValue as IntlDateTimeValue, selection::Kind};
use formatjs_intl_numberformat::Options as NumberFormatOptions;
use formatjs_intl_pluralrules::instance::Options as PluralRulesOptions;
use serde::{Serialize, de::DeserializeOwned};
use std::cell::RefCell;
use std::sync::Arc;

thread_local! {
    // Compiled messages are cached process-wide with their formatters, so the zone of the
    // calling `Intl` is passed here instead of compiling every message once per zone.
    static TIME_ZONE: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub(crate) fn with_time_zone<T>(time_zone: Option<&str>, format: impl FnOnce() -> T) -> T {
    // Restored on drop because an `on_error` callback can format with another `Intl`.
    struct Restore(Option<String>);
    impl Drop for Restore {
        fn drop(&mut self) {
            TIME_ZONE.set(self.0.take());
        }
    }
    let _restore = Restore(TIME_ZONE.replace(time_zone.map(str::to_owned)));
    format()
}

pub(crate) fn options() -> Options {
    Options::with_formatters(Arc::new(MessageFormatters))
}

struct MessageFormatters;

fn formatter_error(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorCode::Formatter, error.to_string())
}

// Skeleton options serialize to ECMA-402 names, which the formatters read.
fn convert_options<T: DeserializeOwned>(options: &impl Serialize) -> Result<T> {
    serde_json::to_value(options)
        .and_then(serde_json::from_value)
        .map_err(formatter_error)
}

fn number_string(value: NumericValue) -> String {
    match value {
        NumericValue::Float(value) => format::number_string(value),
        NumericValue::Integer(value) => value.to_string(),
        NumericValue::Unsigned(value) => value.to_string(),
    }
}

fn format_datetime_value(
    locale: &Locale,
    value: &IntlDateTimeValue,
    kind: DateTimeKind,
    options: &DateTimeFormatOptions,
) -> Result<String> {
    // Explicit fields win over the argument type, so `{v, time, ::yMMMd}` prints a date.
    let default_to_time =
        kind == DateTimeKind::Time && *options == DateTimeFormatOptions::default();
    let options = convert_options(options)?;
    TIME_ZONE.with_borrow(|time_zone| {
        format::create_datetime_formatter(
            &locale.to_string(),
            time_zone.as_deref(),
            options,
            default_to_time,
        )
        .and_then(|formatter| formatter.format(value))
        .map_err(formatter_error)
    })
}

impl Formatters for MessageFormatters {
    fn format_number(
        &self,
        locale: &Locale,
        value: NumericValue,
        options: &ExtendedNumberFormatOptions,
    ) -> Result<String> {
        let options: NumberFormatOptions = convert_options(options)?;
        format::number_registry()
            .create(&[locale.to_string()], &options)
            .and_then(|formatter| formatter.format(&number_string(value)))
            .map_err(formatter_error)
    }

    fn format_datetime(
        &self,
        locale: &Locale,
        value: DateTimeValue,
        kind: DateTimeKind,
        options: &DateTimeFormatOptions,
    ) -> Result<String> {
        let days = format::days_from_civil(value.year.into(), value.month.into(), value.day.into());
        let seconds =
            i64::from(value.hour) * 3_600 + i64::from(value.minute) * 60 + i64::from(value.second);
        let value = format::plain_value(
            Kind::PlainDateTime,
            days * format::MICROSECONDS_PER_DAY
                + seconds * 1_000_000
                + i64::from(value.nanosecond) / 1_000,
        );
        format_datetime_value(locale, &value, kind, options)
    }

    fn format_instant(
        &self,
        locale: &Locale,
        epoch_milliseconds: f64,
        kind: DateTimeKind,
        options: &DateTimeFormatOptions,
    ) -> Result<String> {
        let value = IntlDateTimeValue::Number(epoch_milliseconds);
        format_datetime_value(locale, &value, kind, options)
    }

    fn plural_category(
        &self,
        locale: &Locale,
        value: NumericValue,
        plural_type: PluralType,
    ) -> Result<PluralCategory> {
        let options = PluralRulesOptions {
            kind: Some(
                match plural_type {
                    PluralType::Cardinal => "cardinal",
                    PluralType::Ordinal => "ordinal",
                }
                .to_owned(),
            ),
            ..Default::default()
        };
        let registry = format::plural_registry();
        let category = registry
            .negotiate(&[locale.to_string()], false)
            .and_then(|locale| registry.create(&locale, &options))
            .and_then(|rules| rules.select(&number_string(value)))
            .map_err(formatter_error)?;
        PluralCategory::get_for_cldr_string(category)
            .ok_or_else(|| formatter_error(format_args!("Unknown plural category: {category}")))
    }
}
