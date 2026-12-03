from datetime import date, datetime, time, timedelta
from typing import Literal, TypedDict

Unit = Literal[
    "year",
    "month",
    "week",
    "day",
    "hour",
    "minute",
    "second",
    "millisecond",
    "microsecond",
    "nanosecond",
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
Overflow = Literal["constrain", "reject"]
Disambiguation = Literal["compatible", "earlier", "later", "reject"]
OffsetDisambiguation = Literal["use", "prefer", "ignore", "reject"]

class DurationDict(TypedDict):
    years: int
    months: int
    weeks: int
    days: int
    hours: int
    minutes: int
    seconds: int
    milliseconds: int
    microseconds: int
    nanoseconds: int

class Duration:
    years: int
    months: int
    weeks: int
    days: int
    hours: int
    minutes: int
    seconds: int
    milliseconds: int
    microseconds: int
    nanoseconds: int
    sign: int
    blank: bool

    def __init__(
        self,
        years: int = 0,
        months: int = 0,
        weeks: int = 0,
        days: int = 0,
        hours: int = 0,
        minutes: int = 0,
        seconds: int = 0,
        milliseconds: int = 0,
        microseconds: int = 0,
        nanoseconds: int = 0,
    ) -> None: ...
    @staticmethod
    def from_str(text: str) -> Duration: ...
    def negated(self) -> Duration: ...
    def abs(self) -> Duration: ...
    def with_fields(
        self,
        *,
        years: int | None = None,
        months: int | None = None,
        weeks: int | None = None,
        days: int | None = None,
        hours: int | None = None,
        minutes: int | None = None,
        seconds: int | None = None,
        milliseconds: int | None = None,
        microseconds: int | None = None,
        nanoseconds: int | None = None,
    ) -> Duration: ...
    def add(
        self,
        other: Duration,
        *,
        relative_to: PlainDate | PlainDateTime | ZonedDateTime | None = None,
    ) -> Duration: ...
    def subtract(
        self,
        other: Duration,
        *,
        relative_to: PlainDate | PlainDateTime | ZonedDateTime | None = None,
    ) -> Duration: ...
    def round(
        self,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
        relative_to: PlainDate | PlainDateTime | ZonedDateTime | None = None,
    ) -> Duration: ...
    def total(
        self,
        unit: Unit,
        *,
        relative_to: PlainDate | PlainDateTime | ZonedDateTime | None = None,
    ) -> float: ...
    def to_dict(self) -> DurationDict: ...
    @staticmethod
    def compare(
        a: Duration,
        b: Duration,
        *,
        relative_to: PlainDate | PlainDateTime | ZonedDateTime | None = None,
    ) -> int: ...
    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...
    def __neg__(self) -> Duration: ...
    def __abs__(self) -> Duration: ...

class Instant:
    epoch_milliseconds: int
    epoch_nanoseconds: int

    def __init__(self, epoch_nanoseconds: int) -> None: ...
    @staticmethod
    def from_str(text: str) -> Instant: ...
    @staticmethod
    def from_epoch_milliseconds(epoch_milliseconds: int) -> Instant: ...
    @staticmethod
    def from_epoch_nanoseconds(epoch_nanoseconds: int) -> Instant: ...
    def add(self, duration: Duration) -> Instant: ...
    def subtract(self, duration: Duration) -> Instant: ...
    def until(
        self,
        other: Instant,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Duration: ...
    def since(
        self,
        other: Instant,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Duration: ...
    def round(
        self,
        smallest_unit: Unit,
        *,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Instant: ...
    def equals(self, other: Instant) -> bool: ...
    def to_zoned_date_time_iso(self, time_zone: str) -> ZonedDateTime: ...
    @staticmethod
    def compare(a: Instant, b: Instant) -> int: ...
    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...
    def __hash__(self) -> int: ...
    def __eq__(self, other: object) -> bool: ...
    def __lt__(self, other: Instant) -> bool: ...
    def __le__(self, other: Instant) -> bool: ...
    def __gt__(self, other: Instant) -> bool: ...
    def __ge__(self, other: Instant) -> bool: ...

class PlainTime:
    hour: int
    minute: int
    second: int
    millisecond: int
    microsecond: int
    nanosecond: int

    def __init__(
        self,
        hour: int = 0,
        minute: int = 0,
        second: int = 0,
        millisecond: int = 0,
        microsecond: int = 0,
        nanosecond: int = 0,
    ) -> None: ...
    @staticmethod
    def from_str(text: str) -> PlainTime: ...
    def with_fields(
        self,
        *,
        hour: int | None = None,
        minute: int | None = None,
        second: int | None = None,
        millisecond: int | None = None,
        microsecond: int | None = None,
        nanosecond: int | None = None,
        overflow: Overflow = "constrain",
    ) -> PlainTime: ...
    def add(self, duration: Duration) -> PlainTime: ...
    def subtract(self, duration: Duration) -> PlainTime: ...
    def until(
        self,
        other: PlainTime,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Duration: ...
    def since(
        self,
        other: PlainTime,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Duration: ...
    def round(
        self,
        smallest_unit: Unit,
        *,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> PlainTime: ...
    def equals(self, other: PlainTime) -> bool: ...
    @staticmethod
    def compare(a: PlainTime, b: PlainTime) -> int: ...
    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...
    def __hash__(self) -> int: ...
    def __eq__(self, other: object) -> bool: ...
    def __lt__(self, other: PlainTime) -> bool: ...
    def __le__(self, other: PlainTime) -> bool: ...
    def __gt__(self, other: PlainTime) -> bool: ...
    def __ge__(self, other: PlainTime) -> bool: ...

class PlainDate:
    calendar_id: str
    era: str | None
    era_year: int | None
    year: int
    month: int
    month_code: str
    day: int
    day_of_week: int
    day_of_year: int
    week_of_year: int | None
    year_of_week: int | None
    days_in_week: int
    days_in_month: int
    days_in_year: int
    months_in_year: int
    in_leap_year: bool

    def __init__(
        self,
        year: int,
        month: int,
        day: int,
        calendar: str = "iso8601",
    ) -> None: ...
    @staticmethod
    def from_str(text: str) -> PlainDate: ...
    def with_fields(
        self,
        *,
        year: int | None = None,
        month: int | None = None,
        month_code: str | None = None,
        day: int | None = None,
        overflow: Overflow = "constrain",
    ) -> PlainDate: ...
    def with_calendar(self, calendar: str) -> PlainDate: ...
    def add(self, duration: Duration, *, overflow: Overflow = "constrain") -> PlainDate: ...
    def subtract(self, duration: Duration, *, overflow: Overflow = "constrain") -> PlainDate: ...
    def until(
        self,
        other: PlainDate,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Duration: ...
    def since(
        self,
        other: PlainDate,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Duration: ...
    def equals(self, other: PlainDate) -> bool: ...
    def to_plain_date_time(self, time: PlainTime | None = None) -> PlainDateTime: ...
    def to_zoned_date_time(
        self,
        time_zone: str,
        *,
        plain_time: PlainTime | None = None,
    ) -> ZonedDateTime: ...
    def to_plain_year_month(self) -> PlainYearMonth: ...
    def to_plain_month_day(self) -> PlainMonthDay: ...
    @staticmethod
    def compare(a: PlainDate, b: PlainDate) -> int: ...
    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...
    def __lt__(self, other: PlainDate) -> bool: ...
    def __le__(self, other: PlainDate) -> bool: ...
    def __gt__(self, other: PlainDate) -> bool: ...
    def __ge__(self, other: PlainDate) -> bool: ...

class PlainDateTime:
    calendar_id: str
    era: str | None
    era_year: int | None
    year: int
    month: int
    month_code: str
    day: int
    hour: int
    minute: int
    second: int
    millisecond: int
    microsecond: int
    nanosecond: int
    day_of_week: int
    day_of_year: int
    week_of_year: int | None
    year_of_week: int | None
    days_in_week: int
    days_in_month: int
    days_in_year: int
    months_in_year: int
    in_leap_year: bool

    def __init__(
        self,
        year: int,
        month: int,
        day: int,
        hour: int = 0,
        minute: int = 0,
        second: int = 0,
        millisecond: int = 0,
        microsecond: int = 0,
        nanosecond: int = 0,
        calendar: str = "iso8601",
    ) -> None: ...
    @staticmethod
    def from_str(text: str) -> PlainDateTime: ...
    def with_fields(
        self,
        *,
        year: int | None = None,
        month: int | None = None,
        month_code: str | None = None,
        day: int | None = None,
        hour: int | None = None,
        minute: int | None = None,
        second: int | None = None,
        millisecond: int | None = None,
        microsecond: int | None = None,
        nanosecond: int | None = None,
        overflow: Overflow = "constrain",
    ) -> PlainDateTime: ...
    def with_plain_time(self, time: PlainTime | None = None) -> PlainDateTime: ...
    def with_calendar(self, calendar: str) -> PlainDateTime: ...
    def add(self, duration: Duration, *, overflow: Overflow = "constrain") -> PlainDateTime: ...
    def subtract(self, duration: Duration, *, overflow: Overflow = "constrain") -> PlainDateTime: ...
    def until(
        self,
        other: PlainDateTime,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Duration: ...
    def since(
        self,
        other: PlainDateTime,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Duration: ...
    def round(
        self,
        smallest_unit: Unit,
        *,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> PlainDateTime: ...
    def equals(self, other: PlainDateTime) -> bool: ...
    def to_plain_date(self) -> PlainDate: ...
    def to_plain_time(self) -> PlainTime: ...
    def to_zoned_date_time(
        self,
        time_zone: str,
        *,
        disambiguation: Disambiguation = "compatible",
    ) -> ZonedDateTime: ...
    @staticmethod
    def compare(a: PlainDateTime, b: PlainDateTime) -> int: ...
    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...
    def __lt__(self, other: PlainDateTime) -> bool: ...
    def __le__(self, other: PlainDateTime) -> bool: ...
    def __gt__(self, other: PlainDateTime) -> bool: ...
    def __ge__(self, other: PlainDateTime) -> bool: ...

class PlainYearMonth:
    calendar_id: str
    era: str | None
    era_year: int | None
    year: int
    month: int
    month_code: str
    days_in_month: int
    days_in_year: int
    months_in_year: int
    in_leap_year: bool

    def __init__(
        self,
        year: int,
        month: int,
        calendar: str = "iso8601",
        reference_iso_day: int = 1,
    ) -> None: ...
    @staticmethod
    def from_str(text: str) -> PlainYearMonth: ...
    def with_fields(
        self,
        *,
        year: int | None = None,
        month: int | None = None,
        month_code: str | None = None,
        overflow: Overflow = "constrain",
    ) -> PlainYearMonth: ...
    def add(self, duration: Duration, *, overflow: Overflow = "constrain") -> PlainYearMonth: ...
    def subtract(self, duration: Duration, *, overflow: Overflow = "constrain") -> PlainYearMonth: ...
    def until(
        self,
        other: PlainYearMonth,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Duration: ...
    def since(
        self,
        other: PlainYearMonth,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Duration: ...
    def equals(self, other: PlainYearMonth) -> bool: ...
    def to_plain_date(self, day: int) -> PlainDate: ...
    @staticmethod
    def compare(a: PlainYearMonth, b: PlainYearMonth) -> int: ...
    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...
    def __lt__(self, other: PlainYearMonth) -> bool: ...
    def __le__(self, other: PlainYearMonth) -> bool: ...
    def __gt__(self, other: PlainYearMonth) -> bool: ...
    def __ge__(self, other: PlainYearMonth) -> bool: ...

class PlainMonthDay:
    calendar_id: str
    month_code: str
    day: int

    def __init__(
        self,
        month: int,
        day: int,
        calendar: str = "iso8601",
        reference_iso_year: int = 1972,
    ) -> None: ...
    @staticmethod
    def from_str(text: str) -> PlainMonthDay: ...
    def with_fields(
        self,
        *,
        month: int | None = None,
        month_code: str | None = None,
        day: int | None = None,
        overflow: Overflow = "constrain",
    ) -> PlainMonthDay: ...
    def equals(self, other: PlainMonthDay) -> bool: ...
    def to_plain_date(self, year: int) -> PlainDate: ...
    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...

class ZonedDateTime:
    calendar_id: str
    time_zone_id: str
    era: str | None
    era_year: int | None
    year: int
    month: int
    month_code: str
    day: int
    hour: int
    minute: int
    second: int
    millisecond: int
    microsecond: int
    nanosecond: int
    epoch_milliseconds: int
    epoch_nanoseconds: int
    day_of_week: int
    day_of_year: int
    week_of_year: int | None
    year_of_week: int | None
    hours_in_day: float
    days_in_week: int
    days_in_month: int
    days_in_year: int
    months_in_year: int
    in_leap_year: bool
    offset_nanoseconds: int
    offset: str

    def __init__(
        self,
        epoch_nanoseconds: int,
        time_zone: str,
        calendar: str = "iso8601",
    ) -> None: ...
    @staticmethod
    def from_str(
        text: str,
        *,
        disambiguation: Disambiguation = "compatible",
        offset: OffsetDisambiguation = "reject",
    ) -> ZonedDateTime: ...
    def with_fields(
        self,
        *,
        year: int | None = None,
        month: int | None = None,
        month_code: str | None = None,
        day: int | None = None,
        hour: int | None = None,
        minute: int | None = None,
        second: int | None = None,
        millisecond: int | None = None,
        microsecond: int | None = None,
        nanosecond: int | None = None,
        overflow: Overflow = "constrain",
        disambiguation: Disambiguation = "compatible",
        offset: OffsetDisambiguation = "prefer",
    ) -> ZonedDateTime: ...
    def with_plain_time(self, time: PlainTime | None = None) -> ZonedDateTime: ...
    def with_time_zone(self, time_zone: str) -> ZonedDateTime: ...
    def with_calendar(self, calendar: str) -> ZonedDateTime: ...
    def add(self, duration: Duration, *, overflow: Overflow = "constrain") -> ZonedDateTime: ...
    def subtract(self, duration: Duration, *, overflow: Overflow = "constrain") -> ZonedDateTime: ...
    def until(
        self,
        other: ZonedDateTime,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Duration: ...
    def since(
        self,
        other: ZonedDateTime,
        *,
        largest_unit: Unit | None = None,
        smallest_unit: Unit | None = None,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> Duration: ...
    def round(
        self,
        smallest_unit: Unit,
        *,
        rounding_increment: int = 1,
        rounding_mode: RoundingMode | None = None,
    ) -> ZonedDateTime: ...
    def start_of_day(self) -> ZonedDateTime: ...
    def get_time_zone_transition(
        self, direction: Literal["next", "previous"]
    ) -> ZonedDateTime | None: ...
    def equals(self, other: ZonedDateTime) -> bool: ...
    def to_instant(self) -> Instant: ...
    def to_plain_date(self) -> PlainDate: ...
    def to_plain_time(self) -> PlainTime: ...
    def to_plain_date_time(self) -> PlainDateTime: ...
    @staticmethod
    def compare(a: ZonedDateTime, b: ZonedDateTime) -> int: ...
    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...
    def __eq__(self, other: object) -> bool: ...
    def __lt__(self, other: ZonedDateTime) -> bool: ...
    def __le__(self, other: ZonedDateTime) -> bool: ...
    def __gt__(self, other: ZonedDateTime) -> bool: ...
    def __ge__(self, other: ZonedDateTime) -> bool: ...

class Now:
    @staticmethod
    def time_zone_id() -> str: ...
    @staticmethod
    def instant() -> Instant: ...
    @staticmethod
    def zoned_date_time_iso(time_zone: str | None = None) -> ZonedDateTime: ...
    @staticmethod
    def plain_date_time_iso(time_zone: str | None = None) -> PlainDateTime: ...
    @staticmethod
    def plain_date_iso(time_zone: str | None = None) -> PlainDate: ...
    @staticmethod
    def plain_time_iso(time_zone: str | None = None) -> PlainTime: ...

def duration_from_timedelta(delta: timedelta) -> Duration: ...
def duration_to_timedelta(duration: Duration) -> timedelta: ...
def instant_from_datetime(value: datetime) -> Instant: ...
def instant_to_datetime(instant: Instant) -> datetime: ...
def zoned_from_datetime(value: datetime, time_zone: str | None = None) -> ZonedDateTime: ...
def zoned_to_datetime(value: ZonedDateTime) -> datetime: ...
def plain_date_from_date(value: date) -> PlainDate: ...
def plain_date_to_date(value: PlainDate) -> date: ...
def plain_time_from_time(value: time) -> PlainTime: ...
def plain_time_to_time(value: PlainTime) -> time: ...
def plain_date_time_from_datetime(value: datetime) -> PlainDateTime: ...
def plain_date_time_to_datetime(value: PlainDateTime) -> datetime: ...
