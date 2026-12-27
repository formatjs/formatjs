"""High-level internationalization runtime."""

import base64
import hashlib
from collections.abc import Callable, Iterable, Mapping
from dataclasses import dataclass
from datetime import date, datetime, time, timedelta
from decimal import Decimal
from enum import StrEnum
from typing import Literal, NotRequired, TypedDict

from intl._native import Intl as _NativeIntl
from intl._native import MessageCatalog as _NativeMessageCatalog
from intl._native import negotiate

MessageValue = str | bool | int | float | date | datetime | None
DateTimeInput = date | datetime | time | int | float
NumberInput = int | float | str | Decimal


class DurationDict(TypedDict, total=False):
    years: int | float
    months: int | float
    weeks: int | float
    days: int | float
    hours: int | float
    minutes: int | float
    seconds: int | float
    milliseconds: int | float
    microseconds: int | float
    nanoseconds: int | float


DurationInput = DurationDict | Mapping[str, int | float] | timedelta


class NumberFormatPart(TypedDict):
    type: str
    value: str
    source: NotRequired[str]


class DateTimeFormatPart(TypedDict):
    type: str
    value: str
    source: NotRequired[str]


class ListFormatPart(TypedDict):
    type: Literal["element", "literal"]
    value: str


class DurationFormatPart(TypedDict):
    type: str
    value: str
    unit: NotRequired[str]


PluralCategory = Literal["zero", "one", "two", "few", "many", "other"]
RelativeTimeUnit = Literal[
    "year",
    "years",
    "quarter",
    "quarters",
    "month",
    "months",
    "week",
    "weeks",
    "day",
    "days",
    "hour",
    "hours",
    "minute",
    "minutes",
    "second",
    "seconds",
]
RoundingMode = Literal[
    "ceil",
    "floor",
    "expand",
    "trunc",
    "halfCeil",
    "halfFloor",
    "halfExpand",
    "halfTrunc",
    "halfEven",
]
DateTimeStyle = Literal["full", "long", "medium", "short"]
DurationUnitStyle = Literal["long", "short", "narrow", "numeric", "2-digit"]
DurationSubsecondStyle = Literal["long", "short", "narrow", "numeric"]
DurationDisplay = Literal["always", "auto"]


def _to_camel(name: str) -> str:
    head, *tail = name.split("_")
    return head + "".join(part.title() for part in tail)


def _options(**kwargs: object) -> dict[str, object] | None:
    result = {_to_camel(key): value for key, value in kwargs.items() if value is not None}
    return result or None


def _generate_id(default_message: str, description: str | None) -> str:
    content = " ".join(default_message.split())
    if description is not None:
        content += f"#{description}"
    return base64.b64encode(hashlib.sha512(content.encode()).digest()).decode()[:10]


@dataclass(frozen=True, slots=True)
class MessageDescriptor:
    default_message: str
    id: str = ""
    description: str | None = None

    def __post_init__(self) -> None:
        if not self.id:
            object.__setattr__(
                self,
                "id",
                _generate_id(self.default_message, self.description),
            )


def define_message(
    *,
    default_message: str,
    id: str | None = None,
    description: str | None = None,
) -> MessageDescriptor:
    return MessageDescriptor(
        id=id or "",
        default_message=default_message,
        description=description,
    )


class IntlErrorCode(StrEnum):
    FORMAT_ERROR = "FORMAT_ERROR"
    MISSING_TRANSLATION = "MISSING_TRANSLATION"


class MessageSource(StrEnum):
    TRANSLATION = "translation"
    DEFAULT_CATALOG = "default_catalog"
    DEFAULT_MESSAGE = "default_message"


class IntlError(Exception):
    def __init__(
        self,
        code: IntlErrorCode,
        descriptor: MessageDescriptor,
        locale: str,
        source: MessageSource,
        message: str,
    ) -> None:
        super().__init__(message)
        self.code = code
        self.descriptor = descriptor
        self.locale = locale
        self.source = source
        self.message = message


@dataclass(frozen=True, slots=True, init=False)
class MessageCatalog:
    _native: _NativeMessageCatalog

    def __init__(self, messages: Mapping[str, Mapping[str, str]]) -> None:
        object.__setattr__(
            self,
            "_native",
            _NativeMessageCatalog(
                {locale: dict(locale_messages) for locale, locale_messages in messages.items()}
            ),
        )

    def negotiate(self, requested_locales: list[str], default_locale: str) -> str:
        return self._native.negotiate(requested_locales, default_locale)


class Intl:
    def __init__(
        self,
        requested_locales: list[str],
        default_locale: str,
        messages: Mapping[str, Mapping[str, str]] | MessageCatalog,
        on_error: Callable[[IntlError], None] | None = None,
        *,
        time_zone: str | None = None,
    ) -> None:
        def handle_error(
            code: str,
            message_id: str,
            default_message: str,
            description: str | None,
            locale: str,
            source: str,
            message: str,
        ) -> None:
            if on_error is not None:
                on_error(
                    IntlError(
                        code=IntlErrorCode(code),
                        descriptor=MessageDescriptor(
                            id=message_id,
                            default_message=default_message,
                            description=description,
                        ),
                        locale=locale,
                        source=MessageSource(source),
                        message=message,
                    )
                )

        self._native = _NativeIntl(
            requested_locales,
            default_locale,
            messages._native
            if isinstance(messages, MessageCatalog)
            else {locale: dict(locale_messages) for locale, locale_messages in messages.items()},
            handle_error if on_error is not None else None,
            time_zone,
        )

    @property
    def locale(self) -> str:
        return self._native.locale

    @property
    def time_zone(self) -> str | None:
        return self._native.time_zone

    def format_message(
        self,
        descriptor: MessageDescriptor | str | None = None,
        *,
        id: str | None = None,
        default_message: str | None = None,
        description: str | None = None,
        values: Mapping[str, MessageValue] | None = None,
    ) -> str:
        if isinstance(descriptor, str):
            if id is not None:
                raise TypeError("id was provided twice")
            id = descriptor
        elif descriptor is not None:
            if id is not None or default_message is not None or description is not None:
                raise TypeError("descriptor fields cannot be combined with a descriptor")
            id = descriptor.id or None
            default_message = descriptor.default_message
            description = descriptor.description

        return self._native.format_message(
            id,
            default_message=default_message or "",
            description=description,
            values=dict(values or {}),
        )

    def format_number(
        self,
        value: NumberInput,
        *,
        style: str | None = None,
        currency: str | None = None,
        currency_display: str | None = None,
        currency_sign: str | None = None,
        unit: str | None = None,
        unit_display: str | None = None,
        notation: str | None = None,
        compact_display: str | None = None,
        use_grouping: bool | str | None = None,
        sign_display: str | None = None,
        numbering_system: str | None = None,
        minimum_integer_digits: int | None = None,
        minimum_fraction_digits: int | None = None,
        maximum_fraction_digits: int | None = None,
        minimum_significant_digits: int | None = None,
        maximum_significant_digits: int | None = None,
        rounding_increment: int | None = None,
        rounding_mode: str | None = None,
        rounding_priority: str | None = None,
        trailing_zero_display: str | None = None,
    ) -> str:
        opts = _options(
            style=style,
            currency=currency,
            currency_display=currency_display,
            currency_sign=currency_sign,
            unit=unit,
            unit_display=unit_display,
            notation=notation,
            compact_display=compact_display,
            use_grouping=use_grouping,
            sign_display=sign_display,
            numbering_system=numbering_system,
            minimum_integer_digits=minimum_integer_digits,
            minimum_fraction_digits=minimum_fraction_digits,
            maximum_fraction_digits=maximum_fraction_digits,
            minimum_significant_digits=minimum_significant_digits,
            maximum_significant_digits=maximum_significant_digits,
            rounding_increment=rounding_increment,
            rounding_mode=rounding_mode,
            rounding_priority=rounding_priority,
            trailing_zero_display=trailing_zero_display,
        )
        return self._native.format_number(value, opts)

    def format_number_to_parts(
        self,
        value: NumberInput,
        *,
        style: str | None = None,
        currency: str | None = None,
        currency_display: str | None = None,
        currency_sign: str | None = None,
        unit: str | None = None,
        unit_display: str | None = None,
        notation: str | None = None,
        compact_display: str | None = None,
        use_grouping: bool | str | None = None,
        sign_display: str | None = None,
        numbering_system: str | None = None,
        minimum_integer_digits: int | None = None,
        minimum_fraction_digits: int | None = None,
        maximum_fraction_digits: int | None = None,
        minimum_significant_digits: int | None = None,
        maximum_significant_digits: int | None = None,
        rounding_increment: int | None = None,
        rounding_mode: str | None = None,
        rounding_priority: str | None = None,
        trailing_zero_display: str | None = None,
    ) -> list[dict[str, str]]:
        opts = _options(
            style=style,
            currency=currency,
            currency_display=currency_display,
            currency_sign=currency_sign,
            unit=unit,
            unit_display=unit_display,
            notation=notation,
            compact_display=compact_display,
            use_grouping=use_grouping,
            sign_display=sign_display,
            numbering_system=numbering_system,
            minimum_integer_digits=minimum_integer_digits,
            minimum_fraction_digits=minimum_fraction_digits,
            maximum_fraction_digits=maximum_fraction_digits,
            minimum_significant_digits=minimum_significant_digits,
            maximum_significant_digits=maximum_significant_digits,
            rounding_increment=rounding_increment,
            rounding_mode=rounding_mode,
            rounding_priority=rounding_priority,
            trailing_zero_display=trailing_zero_display,
        )
        return self._native.format_number_to_parts(value, opts)

    def format_date(
        self,
        value: DateTimeInput,
        *,
        calendar: str | None = None,
        numbering_system: str | None = None,
        time_zone: str | None = None,
        hour12: bool | None = None,
        hour_cycle: str | None = None,
        weekday: str | None = None,
        era: str | None = None,
        year: str | None = None,
        month: str | None = None,
        day: str | None = None,
        day_period: str | None = None,
        hour: str | None = None,
        minute: str | None = None,
        second: str | None = None,
        fractional_second_digits: int | None = None,
        time_zone_name: str | None = None,
        date_style: str | None = None,
        time_style: str | None = None,
        format_matcher: str | None = None,
    ) -> str:
        opts = _options(
            calendar=calendar,
            numbering_system=numbering_system,
            time_zone=time_zone,
            hour12=hour12,
            hour_cycle=hour_cycle,
            weekday=weekday,
            era=era,
            year=year,
            month=month,
            day=day,
            day_period=day_period,
            hour=hour,
            minute=minute,
            second=second,
            fractional_second_digits=fractional_second_digits,
            time_zone_name=time_zone_name,
            date_style=date_style,
            time_style=time_style,
            format_matcher=format_matcher,
        )
        return self._native.format_date(value, opts)

    def format_date_to_parts(
        self,
        value: DateTimeInput,
        *,
        calendar: str | None = None,
        numbering_system: str | None = None,
        time_zone: str | None = None,
        hour12: bool | None = None,
        hour_cycle: str | None = None,
        weekday: str | None = None,
        era: str | None = None,
        year: str | None = None,
        month: str | None = None,
        day: str | None = None,
        day_period: str | None = None,
        hour: str | None = None,
        minute: str | None = None,
        second: str | None = None,
        fractional_second_digits: int | None = None,
        time_zone_name: str | None = None,
        date_style: str | None = None,
        time_style: str | None = None,
        format_matcher: str | None = None,
    ) -> list[dict[str, str]]:
        opts = _options(
            calendar=calendar,
            numbering_system=numbering_system,
            time_zone=time_zone,
            hour12=hour12,
            hour_cycle=hour_cycle,
            weekday=weekday,
            era=era,
            year=year,
            month=month,
            day=day,
            day_period=day_period,
            hour=hour,
            minute=minute,
            second=second,
            fractional_second_digits=fractional_second_digits,
            time_zone_name=time_zone_name,
            date_style=date_style,
            time_style=time_style,
            format_matcher=format_matcher,
        )
        return self._native.format_date_to_parts(value, opts)

    def format_time(
        self,
        value: DateTimeInput,
        *,
        calendar: str | None = None,
        numbering_system: str | None = None,
        time_zone: str | None = None,
        hour12: bool | None = None,
        hour_cycle: str | None = None,
        weekday: str | None = None,
        era: str | None = None,
        year: str | None = None,
        month: str | None = None,
        day: str | None = None,
        day_period: str | None = None,
        hour: str | None = None,
        minute: str | None = None,
        second: str | None = None,
        fractional_second_digits: int | None = None,
        time_zone_name: str | None = None,
        date_style: str | None = None,
        time_style: str | None = None,
        format_matcher: str | None = None,
    ) -> str:
        opts = _options(
            calendar=calendar,
            numbering_system=numbering_system,
            time_zone=time_zone,
            hour12=hour12,
            hour_cycle=hour_cycle,
            weekday=weekday,
            era=era,
            year=year,
            month=month,
            day=day,
            day_period=day_period,
            hour=hour,
            minute=minute,
            second=second,
            fractional_second_digits=fractional_second_digits,
            time_zone_name=time_zone_name,
            date_style=date_style,
            time_style=time_style,
            format_matcher=format_matcher,
        )
        return self._native.format_time(value, opts)

    def format_time_to_parts(
        self,
        value: DateTimeInput,
        *,
        calendar: str | None = None,
        numbering_system: str | None = None,
        time_zone: str | None = None,
        hour12: bool | None = None,
        hour_cycle: str | None = None,
        weekday: str | None = None,
        era: str | None = None,
        year: str | None = None,
        month: str | None = None,
        day: str | None = None,
        day_period: str | None = None,
        hour: str | None = None,
        minute: str | None = None,
        second: str | None = None,
        fractional_second_digits: int | None = None,
        time_zone_name: str | None = None,
        date_style: str | None = None,
        time_style: str | None = None,
        format_matcher: str | None = None,
    ) -> list[dict[str, str]]:
        opts = _options(
            calendar=calendar,
            numbering_system=numbering_system,
            time_zone=time_zone,
            hour12=hour12,
            hour_cycle=hour_cycle,
            weekday=weekday,
            era=era,
            year=year,
            month=month,
            day=day,
            day_period=day_period,
            hour=hour,
            minute=minute,
            second=second,
            fractional_second_digits=fractional_second_digits,
            time_zone_name=time_zone_name,
            date_style=date_style,
            time_style=time_style,
            format_matcher=format_matcher,
        )
        return self._native.format_time_to_parts(value, opts)

    def format_date_time_range(
        self,
        start: DateTimeInput,
        end: DateTimeInput,
        *,
        calendar: str | None = None,
        numbering_system: str | None = None,
        time_zone: str | None = None,
        hour12: bool | None = None,
        hour_cycle: str | None = None,
        weekday: str | None = None,
        era: str | None = None,
        year: str | None = None,
        month: str | None = None,
        day: str | None = None,
        day_period: str | None = None,
        hour: str | None = None,
        minute: str | None = None,
        second: str | None = None,
        fractional_second_digits: int | None = None,
        time_zone_name: str | None = None,
        date_style: str | None = None,
        time_style: str | None = None,
        format_matcher: str | None = None,
    ) -> str:
        opts = _options(
            calendar=calendar,
            numbering_system=numbering_system,
            time_zone=time_zone,
            hour12=hour12,
            hour_cycle=hour_cycle,
            weekday=weekday,
            era=era,
            year=year,
            month=month,
            day=day,
            day_period=day_period,
            hour=hour,
            minute=minute,
            second=second,
            fractional_second_digits=fractional_second_digits,
            time_zone_name=time_zone_name,
            date_style=date_style,
            time_style=time_style,
            format_matcher=format_matcher,
        )
        return self._native.format_date_time_range(start, end, opts)

    def format_relative_time(
        self,
        value: int | float,
        unit: str = "second",
        *,
        style: str | None = None,
        numeric: str | None = None,
        numbering_system: str | None = None,
    ) -> str:
        opts = _options(
            style=style,
            numeric=numeric,
            numbering_system=numbering_system,
        )
        return self._native.format_relative_time(value, unit, opts)

    def format_plural(
        self,
        value: NumberInput,
        *,
        type: str | None = None,
        notation: str | None = None,
        compact_display: str | None = None,
        minimum_integer_digits: int | None = None,
        minimum_fraction_digits: int | None = None,
        maximum_fraction_digits: int | None = None,
        minimum_significant_digits: int | None = None,
        maximum_significant_digits: int | None = None,
        rounding_increment: int | None = None,
        rounding_mode: str | None = None,
        rounding_priority: str | None = None,
        trailing_zero_display: str | None = None,
    ) -> str:
        opts = _options(
            type=type,
            notation=notation,
            compact_display=compact_display,
            minimum_integer_digits=minimum_integer_digits,
            minimum_fraction_digits=minimum_fraction_digits,
            maximum_fraction_digits=maximum_fraction_digits,
            minimum_significant_digits=minimum_significant_digits,
            maximum_significant_digits=maximum_significant_digits,
            rounding_increment=rounding_increment,
            rounding_mode=rounding_mode,
            rounding_priority=rounding_priority,
            trailing_zero_display=trailing_zero_display,
        )
        return self._native.format_plural(value, opts)

    def format_list(
        self,
        values: Iterable[str],
        *,
        type: str | None = None,
        style: str | None = None,
    ) -> str:
        opts = _options(type=type, style=style)
        return self._native.format_list(list(values), opts)

    def format_list_to_parts(
        self,
        values: Iterable[str],
        *,
        type: str | None = None,
        style: str | None = None,
    ) -> list[dict[str, str]]:
        opts = _options(type=type, style=style)
        return self._native.format_list_to_parts(list(values), opts)

    def format_display_name(
        self,
        value: str,
        *,
        type: str,
        style: str | None = None,
        fallback: str | None = None,
        language_display: str | None = None,
    ) -> str | None:
        opts = _options(
            type=type,
            style=style,
            fallback=fallback,
            language_display=language_display,
        )
        return self._native.format_display_name(value, opts or {})

    def format_duration(
        self,
        value: DurationInput,
        *,
        style: str | None = None,
        numbering_system: str | None = None,
        years: str | None = None,
        years_display: str | None = None,
        months: str | None = None,
        months_display: str | None = None,
        weeks: str | None = None,
        weeks_display: str | None = None,
        days: str | None = None,
        days_display: str | None = None,
        hours: str | None = None,
        hours_display: str | None = None,
        minutes: str | None = None,
        minutes_display: str | None = None,
        seconds: str | None = None,
        seconds_display: str | None = None,
        milliseconds: str | None = None,
        milliseconds_display: str | None = None,
        microseconds: str | None = None,
        microseconds_display: str | None = None,
        nanoseconds: str | None = None,
        nanoseconds_display: str | None = None,
        fractional_digits: int | None = None,
    ) -> str:
        opts = _options(
            style=style,
            numbering_system=numbering_system,
            years=years,
            years_display=years_display,
            months=months,
            months_display=months_display,
            weeks=weeks,
            weeks_display=weeks_display,
            days=days,
            days_display=days_display,
            hours=hours,
            hours_display=hours_display,
            minutes=minutes,
            minutes_display=minutes_display,
            seconds=seconds,
            seconds_display=seconds_display,
            milliseconds=milliseconds,
            milliseconds_display=milliseconds_display,
            microseconds=microseconds,
            microseconds_display=microseconds_display,
            nanoseconds=nanoseconds,
            nanoseconds_display=nanoseconds_display,
            fractional_digits=fractional_digits,
        )
        duration = dict(value) if isinstance(value, Mapping) else value
        return self._native.format_duration(duration, opts)

    def format_duration_to_parts(
        self,
        value: DurationInput,
        *,
        style: str | None = None,
        numbering_system: str | None = None,
        years: str | None = None,
        years_display: str | None = None,
        months: str | None = None,
        months_display: str | None = None,
        weeks: str | None = None,
        weeks_display: str | None = None,
        days: str | None = None,
        days_display: str | None = None,
        hours: str | None = None,
        hours_display: str | None = None,
        minutes: str | None = None,
        minutes_display: str | None = None,
        seconds: str | None = None,
        seconds_display: str | None = None,
        milliseconds: str | None = None,
        milliseconds_display: str | None = None,
        microseconds: str | None = None,
        microseconds_display: str | None = None,
        nanoseconds: str | None = None,
        nanoseconds_display: str | None = None,
        fractional_digits: int | None = None,
    ) -> list[dict[str, str]]:
        opts = _options(
            style=style,
            numbering_system=numbering_system,
            years=years,
            years_display=years_display,
            months=months,
            months_display=months_display,
            weeks=weeks,
            weeks_display=weeks_display,
            days=days,
            days_display=days_display,
            hours=hours,
            hours_display=hours_display,
            minutes=minutes,
            minutes_display=minutes_display,
            seconds=seconds,
            seconds_display=seconds_display,
            milliseconds=milliseconds,
            milliseconds_display=milliseconds_display,
            microseconds=microseconds,
            microseconds_display=microseconds_display,
            nanoseconds=nanoseconds,
            nanoseconds_display=nanoseconds_display,
            fractional_digits=fractional_digits,
        )
        duration = dict(value) if isinstance(value, Mapping) else value
        return self._native.format_duration_to_parts(duration, opts)


__all__ = [
    "DateTimeFormatPart",
    "DateTimeInput",
    "DateTimeStyle",
    "DurationDict",
    "DurationDisplay",
    "DurationFormatPart",
    "DurationInput",
    "DurationSubsecondStyle",
    "DurationUnitStyle",
    "Intl",
    "IntlError",
    "IntlErrorCode",
    "ListFormatPart",
    "MessageCatalog",
    "MessageDescriptor",
    "MessageSource",
    "MessageValue",
    "NumberFormatPart",
    "NumberInput",
    "PluralCategory",
    "RelativeTimeUnit",
    "RoundingMode",
    "define_message",
    "negotiate",
]
