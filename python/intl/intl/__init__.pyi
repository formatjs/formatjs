from collections.abc import Callable, Iterable, Mapping
from dataclasses import dataclass
from datetime import date, datetime, time, timedelta
from decimal import Decimal
from enum import StrEnum
from typing import Literal, NotRequired, TypedDict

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

@dataclass(frozen=True, slots=True)
class MessageDescriptor:
    default_message: str
    id: str = ""
    description: str | None = None
    def __post_init__(self) -> None: ...

def define_message(
    *,
    default_message: str,
    id: str | None = None,
    description: str | None = None,
) -> MessageDescriptor: ...

class IntlErrorCode(StrEnum):
    FORMAT_ERROR = "FORMAT_ERROR"
    MISSING_TRANSLATION = "MISSING_TRANSLATION"

class MessageSource(StrEnum):
    TRANSLATION = "translation"
    DEFAULT_CATALOG = "default_catalog"
    DEFAULT_MESSAGE = "default_message"

class IntlError(Exception):
    code: IntlErrorCode
    descriptor: MessageDescriptor
    locale: str
    source: MessageSource
    message: str
    def __init__(
        self,
        code: IntlErrorCode,
        descriptor: MessageDescriptor,
        locale: str,
        source: MessageSource,
        message: str,
    ) -> None: ...

class MessageCatalog:
    def __init__(self, messages: Mapping[str, Mapping[str, str]]) -> None: ...
    def negotiate(self, requested_locales: list[str], default_locale: str) -> str: ...

class Intl:
    def __init__(
        self,
        requested_locales: list[str],
        default_locale: str,
        messages: Mapping[str, Mapping[str, str]] | MessageCatalog,
        on_error: Callable[[IntlError], None] | None = None,
        *,
        time_zone: str | None = None,
    ) -> None: ...
    @property
    def locale(self) -> str: ...
    @property
    def time_zone(self) -> str | None: ...
    def format_message(
        self,
        descriptor: MessageDescriptor | str | None = None,
        *,
        id: str | None = None,
        default_message: str | None = None,
        description: str | None = None,
        values: Mapping[str, MessageValue] | None = None,
    ) -> str: ...
    def format_number(
        self,
        value: NumberInput,
        *,
        style: Literal["decimal", "currency", "percent", "unit"] | None = None,
        currency: str | None = None,
        currency_display: Literal["symbol", "narrowSymbol", "code", "name"] | None = None,
        currency_sign: Literal["standard", "accounting"] | None = None,
        unit: str | None = None,
        unit_display: Literal["long", "short", "narrow"] | None = None,
        notation: Literal["standard", "scientific", "engineering", "compact"] | None = None,
        compact_display: Literal["short", "long"] | None = None,
        use_grouping: bool | Literal["always", "auto", "min2"] | None = None,
        sign_display: Literal["auto", "always", "exceptZero", "negative", "never"] | None = None,
        numbering_system: str | None = None,
        minimum_integer_digits: int | None = None,
        minimum_fraction_digits: int | None = None,
        maximum_fraction_digits: int | None = None,
        minimum_significant_digits: int | None = None,
        maximum_significant_digits: int | None = None,
        rounding_increment: int | None = None,
        rounding_mode: RoundingMode | None = None,
        rounding_priority: Literal["auto", "morePrecision", "lessPrecision"] | None = None,
        trailing_zero_display: Literal["auto", "stripIfInteger"] | None = None,
    ) -> str: ...
    def format_number_to_parts(
        self,
        value: NumberInput,
        *,
        style: Literal["decimal", "currency", "percent", "unit"] | None = None,
        currency: str | None = None,
        currency_display: Literal["symbol", "narrowSymbol", "code", "name"] | None = None,
        currency_sign: Literal["standard", "accounting"] | None = None,
        unit: str | None = None,
        unit_display: Literal["long", "short", "narrow"] | None = None,
        notation: Literal["standard", "scientific", "engineering", "compact"] | None = None,
        compact_display: Literal["short", "long"] | None = None,
        use_grouping: bool | Literal["always", "auto", "min2"] | None = None,
        sign_display: Literal["auto", "always", "exceptZero", "negative", "never"] | None = None,
        numbering_system: str | None = None,
        minimum_integer_digits: int | None = None,
        minimum_fraction_digits: int | None = None,
        maximum_fraction_digits: int | None = None,
        minimum_significant_digits: int | None = None,
        maximum_significant_digits: int | None = None,
        rounding_increment: int | None = None,
        rounding_mode: RoundingMode | None = None,
        rounding_priority: Literal["auto", "morePrecision", "lessPrecision"] | None = None,
        trailing_zero_display: Literal["auto", "stripIfInteger"] | None = None,
    ) -> list[NumberFormatPart]: ...
    def format_date(
        self,
        value: DateTimeInput,
        *,
        calendar: str | None = None,
        numbering_system: str | None = None,
        time_zone: str | None = None,
        hour12: bool | None = None,
        hour_cycle: Literal["h11", "h12", "h23", "h24"] | None = None,
        weekday: Literal["narrow", "short", "long"] | None = None,
        era: Literal["narrow", "short", "long"] | None = None,
        year: Literal["numeric", "2-digit"] | None = None,
        month: Literal["numeric", "2-digit", "narrow", "short", "long"] | None = None,
        day: Literal["numeric", "2-digit"] | None = None,
        day_period: Literal["narrow", "short", "long"] | None = None,
        hour: Literal["numeric", "2-digit"] | None = None,
        minute: Literal["numeric", "2-digit"] | None = None,
        second: Literal["numeric", "2-digit"] | None = None,
        fractional_second_digits: Literal[1, 2, 3] | None = None,
        time_zone_name: Literal[
            "short", "long", "shortOffset", "longOffset", "shortGeneric", "longGeneric"
        ]
        | None = None,
        date_style: DateTimeStyle | None = None,
        time_style: DateTimeStyle | None = None,
        format_matcher: Literal["basic", "best fit"] | None = None,
    ) -> str: ...
    def format_date_to_parts(
        self,
        value: DateTimeInput,
        *,
        calendar: str | None = None,
        numbering_system: str | None = None,
        time_zone: str | None = None,
        hour12: bool | None = None,
        hour_cycle: Literal["h11", "h12", "h23", "h24"] | None = None,
        weekday: Literal["narrow", "short", "long"] | None = None,
        era: Literal["narrow", "short", "long"] | None = None,
        year: Literal["numeric", "2-digit"] | None = None,
        month: Literal["numeric", "2-digit", "narrow", "short", "long"] | None = None,
        day: Literal["numeric", "2-digit"] | None = None,
        day_period: Literal["narrow", "short", "long"] | None = None,
        hour: Literal["numeric", "2-digit"] | None = None,
        minute: Literal["numeric", "2-digit"] | None = None,
        second: Literal["numeric", "2-digit"] | None = None,
        fractional_second_digits: Literal[1, 2, 3] | None = None,
        time_zone_name: Literal[
            "short", "long", "shortOffset", "longOffset", "shortGeneric", "longGeneric"
        ]
        | None = None,
        date_style: DateTimeStyle | None = None,
        time_style: DateTimeStyle | None = None,
        format_matcher: Literal["basic", "best fit"] | None = None,
    ) -> list[DateTimeFormatPart]: ...
    def format_time(
        self,
        value: DateTimeInput,
        *,
        calendar: str | None = None,
        numbering_system: str | None = None,
        time_zone: str | None = None,
        hour12: bool | None = None,
        hour_cycle: Literal["h11", "h12", "h23", "h24"] | None = None,
        weekday: Literal["narrow", "short", "long"] | None = None,
        era: Literal["narrow", "short", "long"] | None = None,
        year: Literal["numeric", "2-digit"] | None = None,
        month: Literal["numeric", "2-digit", "narrow", "short", "long"] | None = None,
        day: Literal["numeric", "2-digit"] | None = None,
        day_period: Literal["narrow", "short", "long"] | None = None,
        hour: Literal["numeric", "2-digit"] | None = None,
        minute: Literal["numeric", "2-digit"] | None = None,
        second: Literal["numeric", "2-digit"] | None = None,
        fractional_second_digits: Literal[1, 2, 3] | None = None,
        time_zone_name: Literal[
            "short", "long", "shortOffset", "longOffset", "shortGeneric", "longGeneric"
        ]
        | None = None,
        date_style: DateTimeStyle | None = None,
        time_style: DateTimeStyle | None = None,
        format_matcher: Literal["basic", "best fit"] | None = None,
    ) -> str: ...
    def format_time_to_parts(
        self,
        value: DateTimeInput,
        *,
        calendar: str | None = None,
        numbering_system: str | None = None,
        time_zone: str | None = None,
        hour12: bool | None = None,
        hour_cycle: Literal["h11", "h12", "h23", "h24"] | None = None,
        weekday: Literal["narrow", "short", "long"] | None = None,
        era: Literal["narrow", "short", "long"] | None = None,
        year: Literal["numeric", "2-digit"] | None = None,
        month: Literal["numeric", "2-digit", "narrow", "short", "long"] | None = None,
        day: Literal["numeric", "2-digit"] | None = None,
        day_period: Literal["narrow", "short", "long"] | None = None,
        hour: Literal["numeric", "2-digit"] | None = None,
        minute: Literal["numeric", "2-digit"] | None = None,
        second: Literal["numeric", "2-digit"] | None = None,
        fractional_second_digits: Literal[1, 2, 3] | None = None,
        time_zone_name: Literal[
            "short", "long", "shortOffset", "longOffset", "shortGeneric", "longGeneric"
        ]
        | None = None,
        date_style: DateTimeStyle | None = None,
        time_style: DateTimeStyle | None = None,
        format_matcher: Literal["basic", "best fit"] | None = None,
    ) -> list[DateTimeFormatPart]: ...
    def format_date_time_range(
        self,
        start: DateTimeInput,
        end: DateTimeInput,
        *,
        calendar: str | None = None,
        numbering_system: str | None = None,
        time_zone: str | None = None,
        hour12: bool | None = None,
        hour_cycle: Literal["h11", "h12", "h23", "h24"] | None = None,
        weekday: Literal["narrow", "short", "long"] | None = None,
        era: Literal["narrow", "short", "long"] | None = None,
        year: Literal["numeric", "2-digit"] | None = None,
        month: Literal["numeric", "2-digit", "narrow", "short", "long"] | None = None,
        day: Literal["numeric", "2-digit"] | None = None,
        day_period: Literal["narrow", "short", "long"] | None = None,
        hour: Literal["numeric", "2-digit"] | None = None,
        minute: Literal["numeric", "2-digit"] | None = None,
        second: Literal["numeric", "2-digit"] | None = None,
        fractional_second_digits: Literal[1, 2, 3] | None = None,
        time_zone_name: Literal[
            "short", "long", "shortOffset", "longOffset", "shortGeneric", "longGeneric"
        ]
        | None = None,
        date_style: DateTimeStyle | None = None,
        time_style: DateTimeStyle | None = None,
        format_matcher: Literal["basic", "best fit"] | None = None,
    ) -> str: ...
    def format_relative_time(
        self,
        value: int | float,
        unit: RelativeTimeUnit = "second",
        *,
        style: Literal["long", "short", "narrow"] | None = None,
        numeric: Literal["always", "auto"] | None = None,
        numbering_system: str | None = None,
    ) -> str: ...
    def format_plural(
        self,
        value: NumberInput,
        *,
        type: Literal["cardinal", "ordinal"] | None = None,
        notation: Literal["standard", "compact"] | None = None,
        compact_display: Literal["short", "long"] | None = None,
        minimum_integer_digits: int | None = None,
        minimum_fraction_digits: int | None = None,
        maximum_fraction_digits: int | None = None,
        minimum_significant_digits: int | None = None,
        maximum_significant_digits: int | None = None,
        rounding_increment: int | None = None,
        rounding_mode: RoundingMode | None = None,
        rounding_priority: Literal["auto", "morePrecision", "lessPrecision"] | None = None,
        trailing_zero_display: Literal["auto", "stripIfInteger"] | None = None,
    ) -> PluralCategory: ...
    def format_list(
        self,
        values: Iterable[str],
        *,
        type: Literal["conjunction", "disjunction", "unit"] | None = None,
        style: Literal["long", "short", "narrow"] | None = None,
    ) -> str: ...
    def format_list_to_parts(
        self,
        values: Iterable[str],
        *,
        type: Literal["conjunction", "disjunction", "unit"] | None = None,
        style: Literal["long", "short", "narrow"] | None = None,
    ) -> list[ListFormatPart]: ...
    def format_display_name(
        self,
        value: str,
        *,
        type: Literal["language", "region", "script", "currency", "calendar", "dateTimeField"],
        style: Literal["long", "short", "narrow"] | None = None,
        fallback: Literal["code", "none"] | None = None,
        language_display: Literal["dialect", "standard"] | None = None,
    ) -> str | None: ...
    def format_duration(
        self,
        value: DurationInput,
        *,
        style: Literal["long", "short", "narrow", "digital"] | None = None,
        numbering_system: str | None = None,
        years: Literal["long", "short", "narrow"] | None = None,
        years_display: DurationDisplay | None = None,
        months: Literal["long", "short", "narrow"] | None = None,
        months_display: DurationDisplay | None = None,
        weeks: Literal["long", "short", "narrow"] | None = None,
        weeks_display: DurationDisplay | None = None,
        days: Literal["long", "short", "narrow"] | None = None,
        days_display: DurationDisplay | None = None,
        hours: DurationUnitStyle | None = None,
        hours_display: DurationDisplay | None = None,
        minutes: DurationUnitStyle | None = None,
        minutes_display: DurationDisplay | None = None,
        seconds: DurationUnitStyle | None = None,
        seconds_display: DurationDisplay | None = None,
        milliseconds: DurationSubsecondStyle | None = None,
        milliseconds_display: DurationDisplay | None = None,
        microseconds: DurationSubsecondStyle | None = None,
        microseconds_display: DurationDisplay | None = None,
        nanoseconds: DurationSubsecondStyle | None = None,
        nanoseconds_display: DurationDisplay | None = None,
        fractional_digits: int | None = None,
    ) -> str: ...
    def format_duration_to_parts(
        self,
        value: DurationInput,
        *,
        style: Literal["long", "short", "narrow", "digital"] | None = None,
        numbering_system: str | None = None,
        years: Literal["long", "short", "narrow"] | None = None,
        years_display: DurationDisplay | None = None,
        months: Literal["long", "short", "narrow"] | None = None,
        months_display: DurationDisplay | None = None,
        weeks: Literal["long", "short", "narrow"] | None = None,
        weeks_display: DurationDisplay | None = None,
        days: Literal["long", "short", "narrow"] | None = None,
        days_display: DurationDisplay | None = None,
        hours: DurationUnitStyle | None = None,
        hours_display: DurationDisplay | None = None,
        minutes: DurationUnitStyle | None = None,
        minutes_display: DurationDisplay | None = None,
        seconds: DurationUnitStyle | None = None,
        seconds_display: DurationDisplay | None = None,
        milliseconds: DurationSubsecondStyle | None = None,
        milliseconds_display: DurationDisplay | None = None,
        microseconds: DurationSubsecondStyle | None = None,
        microseconds_display: DurationDisplay | None = None,
        nanoseconds: DurationSubsecondStyle | None = None,
        nanoseconds_display: DurationDisplay | None = None,
        fractional_digits: int | None = None,
    ) -> list[DurationFormatPart]: ...

def negotiate(
    requested_locales: list[str],
    default_locale: str,
    available_locales: list[str],
) -> str: ...
