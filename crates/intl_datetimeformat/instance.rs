use crate::{
    Error,
    calendar::CalendarProvider,
    civil::time_clip,
    data::{HourCycle, LocaleData},
    fields::Components,
    matching::Style,
    numbers::NumberFormatters,
    registry::{Registry, Resolution, ResolutionOptions},
    render::{Part, RangeSnapshot, RenderData},
    selection::{Configuration, Kind, Profile, Snapshot},
    timezone::{OffsetInterval, TimeZone, TimeZoneOffset, TimeZoneRegistry, TimeZoneSnapshot},
};
use serde::Serialize;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{Arc, OnceLock},
};

#[derive(Clone, Default)]
pub struct Runtime {
    registry: Rc<RefCell<Registry>>,
    registry_gen: Rc<Cell<u64>>,
    zones: TimeZoneRegistry,
}
impl Runtime {
    pub(crate) fn initial() -> Self {
        #[cfg(feature = "compiled_data")]
        let zones = TimeZoneRegistry::with_compiled_data();
        #[cfg(not(feature = "compiled_data"))]
        let zones = TimeZoneRegistry::default();
        Self {
            registry: Rc::new(RefCell::new(Registry::initial())),
            registry_gen: Rc::new(Cell::new(0)),
            zones,
        }
    }
    #[cfg(feature = "compiled_data")]
    pub fn with_compiled_data() -> Self {
        Self::initial()
    }

    fn bump_registry_gen(&self) {
        self.registry_gen
            .set(self.registry_gen.get().wrapping_add(1));
    }

    pub fn add_locale_data(&self, json: &str) -> Result<(), Error> {
        let result = self.registry.borrow_mut().add_locale_data(json);
        if result.is_ok() {
            self.bump_registry_gen();
        }
        result
    }
    pub fn add_calendar_locale_data(&self, json: &str) -> Result<(), Error> {
        let result = self.registry.borrow_mut().add_calendar_locale_data(json);
        if result.is_ok() {
            self.bump_registry_gen();
        }
        result
    }
    pub fn register_calendar(&self, calendar: String, provider: Arc<dyn CalendarProvider>) {
        let previous = self
            .registry
            .borrow_mut()
            .replace_calendar(calendar, provider);
        self.bump_registry_gen();
        drop(previous);
    }
    pub fn info(&self) -> Result<RuntimeInfo, Error> {
        let registry = self.registry.borrow();
        let default_locale = registry.default_locale().map(str::to_owned);
        let calendars = default_locale
            .as_deref()
            .map(|locale| registry.available_calendars(locale))
            .transpose()?
            .unwrap_or_default();
        Ok(RuntimeInfo {
            available: registry.available_locales().to_vec(),
            default_locale,
            time_zone: self.zones.default_time_zone().identifier().into(),
            calendars,
        })
    }
    pub fn time_zones(&self) -> &TimeZoneRegistry {
        &self.zones
    }
    pub fn available_calendars(&self) -> Vec<String> {
        self.registry.borrow().all_available_calendars().to_vec()
    }
    pub fn supported_locales(
        &self,
        locales: &[String],
        matcher: Option<&str>,
    ) -> Result<Vec<String>, Error> {
        self.registry.borrow().supported_locales(locales, matcher)
    }
    pub fn begin(&self) -> Construction {
        Construction {
            runtime: self.clone(),
            zones: self.zones.snapshot(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInfo {
    pub available: Vec<String>,
    #[serde(rename = "default")]
    pub default_locale: Option<String>,
    pub time_zone: String,
    pub calendars: Vec<String>,
}

pub struct Construction {
    runtime: Runtime,
    zones: TimeZoneSnapshot,
}
impl Construction {
    pub fn resolve(
        &self,
        locales: &[String],
        options: &ResolutionOptions,
    ) -> Result<Resolution, Error> {
        self.runtime.registry.borrow().resolve(locales, options)
    }
    pub(crate) fn resolve_with_data(
        &self,
        locales: &[String],
        options: &ResolutionOptions,
    ) -> Result<(Resolution, Arc<LocaleData>), Error> {
        self.runtime
            .registry
            .borrow()
            .resolve_with_data(locales, options)
    }
    pub(crate) fn resolve_with_data_canonical(
        &self,
        locales: &[String],
        options: &ResolutionOptions,
        already_canonical: bool,
    ) -> Result<(Resolution, Arc<LocaleData>), Error> {
        self.runtime.registry.borrow().resolve_with_data_canonical(
            locales,
            options,
            already_canonical,
        )
    }
    pub fn time_zone(&self, explicit: Option<&str>) -> Result<TimeZone, Error> {
        explicit
            .map(|value| self.zones.resolve(value))
            .unwrap_or_else(|| Ok(self.runtime.zones.default_time_zone()))
    }
    pub fn capture(
        &self,
        resolution: Resolution,
        components: Components,
    ) -> Result<Snapshot, Error> {
        Snapshot::capture(&self.runtime.registry.borrow(), resolution, components)
    }
    pub fn finish(self, configuration: Configuration, zone: TimeZone) -> DateTimeFormat {
        let main = configuration.profile_arc();
        DateTimeFormat {
            runtime: self.runtime,
            configuration,
            zone,
            main,
            numbers: std::array::from_fn(|_| OnceLock::new()),
            main_render_cache: RefCell::new(None),
            tz_cache: Cell::new(None),
        }
    }
}

#[derive(Debug, Clone)]
pub enum DateTimeValue {
    Number(f64),
    Temporal {
        kind: Kind,
        calendar: Option<String>,
        epoch_nanoseconds: i128,
    },
    ZonedDateTime,
}
struct PreparedValue {
    profile: Arc<Profile>,
    epoch_nanoseconds: i128,
    plain: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedOptions {
    pub locale: String,
    pub calendar: String,
    pub numbering_system: String,
    pub time_zone: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hour_cycle: Option<HourCycle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hour12: Option<bool>,
    #[serde(flatten)]
    pub components: Components,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_style: Option<Style>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_style: Option<Style>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ResolvedOptionsRef<'a> {
    pub locale: &'a str,
    pub calendar: &'a str,
    pub numbering_system: &'a str,
    pub time_zone: &'a str,
    pub hour_cycle: Option<HourCycle>,
    pub hour12: Option<bool>,
    pub components: Components,
    pub date_style: Option<Style>,
    pub time_style: Option<Style>,
}

pub struct DateTimeFormat {
    runtime: Runtime,
    configuration: Configuration,
    zone: TimeZone,
    main: Arc<Profile>,
    // Locale and digits stay fixed; Temporal profiles may change precision.
    numbers: [OnceLock<Arc<NumberFormatters>>; 4],
    main_render_cache: RefCell<Option<(u64, RenderData)>>,
    tz_cache: Cell<Option<(u64, OffsetInterval)>>,
}
impl DateTimeFormat {
    fn render_data(&self, profile: &Profile) -> Result<RenderData, Error> {
        let index = profile
            .components
            .fractional_second_digits
            .map(u8::from)
            .unwrap_or(0);
        RenderData::capture_cached(
            &self.runtime.registry.borrow(),
            &self.configuration,
            profile,
            &self.numbers[usize::from(index)],
        )
    }

    fn with_main_render<R>(
        &self,
        f: impl FnOnce(&RenderData) -> Result<R, Error>,
    ) -> Result<R, Error> {
        let generation = self.runtime.registry_gen.get();
        {
            let borrowed = self.main_render_cache.borrow();
            if let Some((cached_gen, render)) = borrowed.as_ref()
                && *cached_gen == generation
            {
                // Cached entries are always built-in Gregorian, which never
                // invokes user calendar callbacks, so holding the borrow is safe.
                return f(render);
            }
        }
        let mut fresh = self.render_data(&self.main)?;
        if fresh.is_builtin_gregorian() {
            fresh.warm_zone_names(&self.zone, &self.main);
            *self.main_render_cache.borrow_mut() = Some((generation, fresh));
            let borrowed = self.main_render_cache.borrow();
            let (_, render) = borrowed.as_ref().expect("main render cache populated");
            return f(render);
        }
        // Do not retain non-Gregorian custom calendar providers in the cache so
        // replaced providers release their contexts immediately.
        f(&fresh)
    }

    fn offset_at_millis(&self, epoch_ms: i64) -> TimeZoneOffset {
        if let Some(seconds) = self.zone.fixed_offset() {
            return TimeZoneOffset {
                seconds,
                in_dst: false,
            };
        }
        let epoch_seconds = epoch_ms.div_euclid(1000);
        let tz_gen = self.runtime.zones.generation();
        if let Some((cached_gen, interval)) = self.tz_cache.get()
            && cached_gen == tz_gen
            && interval.contains(epoch_seconds)
        {
            return interval.offset;
        }
        let (fetched_gen, interval) = self
            .runtime
            .zones
            .offset_interval_at_seconds(&self.zone, epoch_seconds);
        self.tz_cache.set(Some((fetched_gen, interval)));
        interval.offset
    }
    // Zero-allocation borrowed view for the typed C ABI.
    pub(crate) fn resolved_options_ref(&self) -> ResolvedOptionsRef<'_> {
        let resolution = &self.configuration.snapshot.resolution;
        ResolvedOptionsRef {
            locale: &resolution.locale,
            calendar: &resolution.calendar,
            numbering_system: &resolution.numbering_system,
            time_zone: self.zone.identifier(),
            hour_cycle: self.main.hour_cycle,
            hour12: self
                .main
                .hour_cycle
                .map(|cycle| matches!(cycle, HourCycle::H11 | HourCycle::H12)),
            components: if self.configuration.date_style.is_some()
                || self.configuration.time_style.is_some()
            {
                Components::default()
            } else {
                Components {
                    month_standalone: None,
                    weekday_standalone: None,
                    ..self.main.components
                }
            },
            date_style: self.configuration.date_style,
            time_style: self.configuration.time_style,
        }
    }
    // ECMA-402 §11.3.2. https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
    pub fn resolved_options(&self) -> ResolvedOptions {
        let resolution = &self.configuration.snapshot.resolution;
        ResolvedOptions {
            locale: resolution.locale.clone(),
            calendar: resolution.calendar.clone(),
            numbering_system: resolution.numbering_system.clone(),
            time_zone: self.zone.identifier().into(),
            hour_cycle: self.main.hour_cycle,
            hour12: self
                .main
                .hour_cycle
                .map(|cycle| matches!(cycle, HourCycle::H11 | HourCycle::H12)),
            components: if self.configuration.date_style.is_some()
                || self.configuration.time_style.is_some()
            {
                Components::default()
            } else {
                Components {
                    month_standalone: None,
                    weekday_standalone: None,
                    ..self.main.components
                }
            },
            date_style: self.configuration.date_style,
            time_style: self.configuration.time_style,
        }
    }
    fn prepare(&self, value: &DateTimeValue) -> Result<PreparedValue, Error> {
        match value {
            // ECMA-402 §11.5.5 steps 1–4: TimeClip, then convert milliseconds to nanoseconds.
            // https://tc39.es/ecma402/#sec-partitiondatetimepattern
            DateTimeValue::Number(number) => Ok(PreparedValue {
                profile: self.main.clone(),
                epoch_nanoseconds: i128::from(time_clip(*number)?) * 1_000_000,
                plain: false,
            }),
            DateTimeValue::ZonedDateTime => Err(Error::UnsupportedTemporal),
            DateTimeValue::Temporal {
                kind,
                calendar,
                epoch_nanoseconds,
            } => {
                if calendar.as_deref().is_some_and(|calendar| {
                    calendar != self.configuration.snapshot.resolution.calendar
                        && (calendar != "iso8601"
                            || matches!(kind, Kind::PlainYearMonth | Kind::PlainMonthDay))
                }) {
                    return Err(Error::TemporalCalendarMismatch);
                }
                Ok(PreparedValue {
                    profile: self.configuration.temporal(*kind)?,
                    epoch_nanoseconds: *epoch_nanoseconds,
                    plain: *kind != Kind::Instant,
                })
            }
        }
    }
    // ECMA-402 §11.5.7. https://tc39.es/ecma402/#sec-formatdatetimetoparts
    pub fn format_to_parts(&self, value: &DateTimeValue) -> Result<Vec<Part>, Error> {
        if let DateTimeValue::Number(number) = value {
            let epoch_ms = time_clip(*number)?;
            let offset = self.offset_at_millis(epoch_ms);
            return self.with_main_render(|render| {
                render.format_millis_to_parts(
                    &self.configuration,
                    &self.main,
                    &self.zone,
                    epoch_ms,
                    offset,
                )
            });
        }
        let value = self.prepare(value)?;
        let render = self.render_data(&value.profile)?;
        // No registry borrow crosses a user calendar callback.
        render.format(
            &self.configuration,
            &value.profile,
            &self.runtime.zones.snapshot(),
            &self.zone,
            value.epoch_nanoseconds,
            value.plain,
        )
    }
    pub(crate) fn format_number_into(&self, number: f64, out: &mut String) -> Result<(), Error> {
        let epoch_ms = time_clip(number)?;
        let offset = self.offset_at_millis(epoch_ms);
        self.with_main_render(|render| {
            render.format_millis_into(
                &self.configuration,
                &self.main,
                &self.zone,
                epoch_ms,
                offset,
                out,
            )
        })
    }

    pub(crate) fn format_range_numbers_into(
        &self,
        first: f64,
        second: f64,
        out: &mut String,
    ) -> Result<(), Error> {
        let first_ms = time_clip(first)?;
        let second_ms = time_clip(second)?;
        let first_offset = self.offset_at_millis(first_ms);
        let second_offset = self.offset_at_millis(second_ms);
        let handled = self.with_main_render(|render| {
            if !render.is_builtin_gregorian() {
                return Ok(false);
            }
            let snapshot = RangeSnapshot::from_render(render);
            snapshot.format_gregorian_millis_into(
                render,
                &self.configuration,
                &self.main,
                &self.zone,
                first_ms,
                first_offset,
                second_ms,
                second_offset,
                out,
            )?;
            Ok(true)
        })?;
        if !handled {
            let formatted = self.format_range(
                &DateTimeValue::Number(first),
                &DateTimeValue::Number(second),
            )?;
            out.push_str(&formatted);
        }
        Ok(())
    }

    // ECMA-402 §11.5.6. https://tc39.es/ecma402/#sec-formatdatetime
    pub fn format(&self, value: &DateTimeValue) -> Result<String, Error> {
        if let DateTimeValue::Number(number) = value {
            let epoch_ms = time_clip(*number)?;
            let offset = self.offset_at_millis(epoch_ms);
            return self.with_main_render(|render| {
                render.format_millis_to_string(
                    &self.configuration,
                    &self.main,
                    &self.zone,
                    epoch_ms,
                    offset,
                )
            });
        }
        let value = self.prepare(value)?;
        let render = self.render_data(&value.profile)?;
        render.format_to_string(
            &self.configuration,
            &value.profile,
            &self.runtime.zones.snapshot(),
            &self.zone,
            value.epoch_nanoseconds,
            value.plain,
        )
    }
    // ECMA-402 §11.5.8 and §11.5.10. https://tc39.es/ecma402/#sec-formatdatetimerangetoparts
    pub fn format_range_to_parts(
        &self,
        first: &DateTimeValue,
        second: &DateTimeValue,
    ) -> Result<Vec<Part>, Error> {
        if let (DateTimeValue::Number(first), DateTimeValue::Number(second)) = (first, second) {
            let first_ms = time_clip(*first)?;
            let second_ms = time_clip(*second)?;
            let first_offset = self.offset_at_millis(first_ms);
            let second_offset = self.offset_at_millis(second_ms);
            // Fast path when built-in Gregorian: no user calendar callbacks can mutate registry.
            let fast = self.with_main_render(|render| {
                if !render.is_builtin_gregorian() {
                    return Ok(None);
                }
                let snapshot = RangeSnapshot::from_render(render);
                snapshot
                    .format_gregorian_millis_to_parts(
                        render,
                        &self.configuration,
                        &self.main,
                        &self.zone,
                        first_ms,
                        first_offset,
                        second_ms,
                        second_offset,
                    )
                    .map(Some)
            })?;
            if let Some(parts) = fast {
                return Ok(parts);
            }
        }
        match (first, second) {
            (DateTimeValue::Number(_), DateTimeValue::Number(_))
            | (DateTimeValue::ZonedDateTime, DateTimeValue::ZonedDateTime) => {}
            (
                DateTimeValue::Temporal { kind: first, .. },
                DateTimeValue::Temporal { kind: second, .. },
            ) if first == second => {}
            _ => return Err(Error::TemporalTypeMismatch),
        }
        // ECMA-402 §11.5.8 steps 1–8 clip both endpoints before local conversion.
        // https://tc39.es/ecma402/#sec-partitiondatetimerangepattern
        let first = self.prepare(first)?;
        let second = self.prepare(second)?;
        let snapshot =
            RangeSnapshot::capture(&self.runtime.registry.borrow(), &self.configuration)?;
        let zones = self.runtime.zones.snapshot();
        let convert = |value: &PreparedValue| {
            let render = self.render_data(&first.profile)?;
            render.local_time(&zones, &self.zone, value.epoch_nanoseconds, value.plain)
        };
        let local_first = convert(&first)?;
        let local_second = convert(&second)?;
        let render = self.render_data(&first.profile)?;
        snapshot.format(
            &render,
            &self.configuration,
            &first.profile,
            &self.zone,
            &local_first,
            &local_second,
        )
    }
    // ECMA-402 §11.5.9. https://tc39.es/ecma402/#sec-formatdatetimerange
    pub fn format_range(
        &self,
        first: &DateTimeValue,
        second: &DateTimeValue,
    ) -> Result<String, Error> {
        if let (DateTimeValue::Number(first), DateTimeValue::Number(second)) = (first, second) {
            let first_ms = time_clip(*first)?;
            let second_ms = time_clip(*second)?;
            let first_offset = self.offset_at_millis(first_ms);
            let second_offset = self.offset_at_millis(second_ms);
            let fast = self.with_main_render(|render| {
                if !render.is_builtin_gregorian() {
                    return Ok(None);
                }
                let mut out = String::with_capacity(64);
                let snapshot = RangeSnapshot::from_render(render);
                snapshot.format_gregorian_millis_into(
                    render,
                    &self.configuration,
                    &self.main,
                    &self.zone,
                    first_ms,
                    first_offset,
                    second_ms,
                    second_offset,
                    &mut out,
                )?;
                Ok(Some(out))
            })?;
            if let Some(formatted) = fast {
                return Ok(formatted);
            }
        }
        Ok(self
            .format_range_to_parts(first, second)?
            .into_iter()
            .map(|part| part.value)
            .collect())
    }
    // ECMA-262 §21.4.1.21: Expose the formatter's UTC offset in nanoseconds.
    pub fn time_zone_offset_nanoseconds(&self, epoch_nanoseconds: i128) -> i128 {
        let zones = self.runtime.zones.snapshot();
        i128::from(zones.offset_at(&self.zone, epoch_nanoseconds).seconds) * 1_000_000_000
    }
    // Proposal comparison §6.3.46 steps 9.a and 10.b: Expose next/previous transitions.
    pub fn time_zone_transition(&self, epoch_nanoseconds: i128, next: bool) -> Option<i128> {
        let zones = self.runtime.zones.snapshot();
        zones.transition(&self.zone, epoch_nanoseconds, next)
    }
}
