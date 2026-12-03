"""TC39 Temporal primitives backed by FormatJS Rust."""

from datetime import date, datetime, time, timedelta, timezone
from zoneinfo import ZoneInfo

from temporal._native import (
    Duration,
    Instant,
    Now,
    PlainDate,
    PlainDateTime,
    PlainMonthDay,
    PlainTime,
    PlainYearMonth,
    ZonedDateTime,
)


def duration_from_timedelta(delta: timedelta) -> Duration:
    """Convert a Python timedelta into a Temporal Duration."""
    total_us = (delta.days * 86_400 + delta.seconds) * 1_000_000 + delta.microseconds
    sign = -1 if total_us < 0 else 1
    rem = abs(total_us)
    days, rem = divmod(rem, 86_400_000_000)
    hours, rem = divmod(rem, 3_600_000_000)
    minutes, rem = divmod(rem, 60_000_000)
    seconds, rem = divmod(rem, 1_000_000)
    milliseconds, microseconds = divmod(rem, 1_000)
    return Duration(
        days=sign * days,
        hours=sign * hours,
        minutes=sign * minutes,
        seconds=sign * seconds,
        milliseconds=sign * milliseconds,
        microseconds=sign * microseconds,
    )


def duration_to_timedelta(duration: Duration) -> timedelta:
    """Convert a fixed-length Temporal Duration (no years/months/weeks) to timedelta."""
    if duration.years or duration.months or duration.weeks:
        raise ValueError("cannot convert Duration with years, months, or weeks to timedelta")
    total_us = (
        duration.days * 86_400_000_000
        + duration.hours * 3_600_000_000
        + duration.minutes * 60_000_000
        + duration.seconds * 1_000_000
        + duration.milliseconds * 1_000
        + duration.microseconds
        + int(duration.nanoseconds / 1_000)
    )
    return timedelta(microseconds=total_us)


def instant_from_datetime(value: datetime) -> Instant:
    """Convert a timezone-aware Python datetime to a Temporal Instant."""
    if value.tzinfo is None or value.utcoffset() is None:
        raise ValueError("datetime must be timezone-aware")
    utc_dt = value.astimezone(timezone.utc)
    delta = utc_dt - datetime(1970, 1, 1, tzinfo=timezone.utc)
    epoch_ns = ((delta.days * 86_400 + delta.seconds) * 1_000_000 + delta.microseconds) * 1_000
    return Instant(epoch_ns)


def instant_to_datetime(instant: Instant) -> datetime:
    """Convert a Temporal Instant to a UTC-aware Python datetime (microsecond precision)."""
    us = instant.epoch_nanoseconds // 1_000
    return datetime(1970, 1, 1, tzinfo=timezone.utc) + timedelta(microseconds=us)


def zoned_from_datetime(value: datetime, time_zone: str | None = None) -> ZonedDateTime:
    """Convert a timezone-aware Python datetime to a Temporal ZonedDateTime."""
    instant = instant_from_datetime(value)
    if time_zone is None:
        tz = value.tzinfo
        key = getattr(tz, "key", None)
        if isinstance(key, str) and key:
            time_zone = key
        else:
            offset = value.utcoffset()
            assert offset is not None
            total_seconds = int(offset.total_seconds())
            if total_seconds == 0:
                time_zone = "UTC"
            else:
                sign = "-" if total_seconds < 0 else "+"
                rem = abs(total_seconds)
                hours, rem = divmod(rem, 3600)
                minutes, seconds = divmod(rem, 60)
                if seconds:
                    time_zone = f"{sign}{hours:02d}:{minutes:02d}:{seconds:02d}"
                else:
                    time_zone = f"{sign}{hours:02d}:{minutes:02d}"
    return instant.to_zoned_date_time_iso(time_zone)


def zoned_to_datetime(value: ZonedDateTime) -> datetime:
    """Convert a Temporal ZonedDateTime to a timezone-aware Python datetime."""
    utc_dt = instant_to_datetime(value.to_instant())
    tz_id = value.time_zone_id
    if tz_id.startswith(("+", "-")):
        offset = timedelta(microseconds=value.offset_nanoseconds // 1_000)
        return utc_dt.astimezone(timezone(offset))
    return utc_dt.astimezone(ZoneInfo(tz_id))


def plain_date_from_date(value: date) -> PlainDate:
    """Convert a Python date to a Temporal PlainDate."""
    return PlainDate(value.year, value.month, value.day)


def plain_date_to_date(value: PlainDate) -> date:
    """Convert an ISO Temporal PlainDate to a Python date."""
    iso = value.with_calendar("iso8601") if value.calendar_id != "iso8601" else value
    return date(iso.year, iso.month, iso.day)


def plain_time_from_time(value: time) -> PlainTime:
    """Convert a Python time to a Temporal PlainTime."""
    ms, us = divmod(value.microsecond, 1_000)
    return PlainTime(value.hour, value.minute, value.second, ms, us, 0)


def plain_time_to_time(value: PlainTime) -> time:
    """Convert a Temporal PlainTime to a Python time (microsecond precision)."""
    return time(
        value.hour,
        value.minute,
        value.second,
        value.millisecond * 1_000 + value.microsecond,
    )


def plain_date_time_from_datetime(value: datetime) -> PlainDateTime:
    """Convert a Python datetime (ignoring tzinfo) to a Temporal PlainDateTime."""
    ms, us = divmod(value.microsecond, 1_000)
    return PlainDateTime(
        value.year,
        value.month,
        value.day,
        value.hour,
        value.minute,
        value.second,
        ms,
        us,
        0,
    )


def plain_date_time_to_datetime(value: PlainDateTime) -> datetime:
    """Convert a Temporal PlainDateTime to a naive Python datetime (microsecond precision)."""
    iso = value.with_calendar("iso8601") if value.calendar_id != "iso8601" else value
    return datetime(
        iso.year,
        iso.month,
        iso.day,
        iso.hour,
        iso.minute,
        iso.second,
        iso.millisecond * 1_000 + iso.microsecond,
    )


__all__ = [
    "Duration",
    "Instant",
    "Now",
    "PlainDate",
    "PlainDateTime",
    "PlainMonthDay",
    "PlainTime",
    "PlainYearMonth",
    "ZonedDateTime",
    "duration_from_timedelta",
    "duration_to_timedelta",
    "instant_from_datetime",
    "instant_to_datetime",
    "plain_date_from_date",
    "plain_date_time_from_datetime",
    "plain_date_time_to_datetime",
    "plain_date_to_date",
    "plain_time_from_time",
    "plain_time_to_time",
    "zoned_from_datetime",
    "zoned_to_datetime",
]
