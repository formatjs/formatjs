"""Unit tests for the py_intl_temporal bindings."""

from datetime import date, datetime, time, timedelta, timezone
import unittest
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError

from temporal import (
    Duration,
    Instant,
    Now,
    PlainDate,
    PlainDateTime,
    PlainMonthDay,
    PlainTime,
    PlainYearMonth,
    ZonedDateTime,
    duration_from_timedelta,
    duration_to_timedelta,
    instant_from_datetime,
    instant_to_datetime,
    plain_date_from_date,
    plain_date_time_from_datetime,
    plain_date_time_to_datetime,
    plain_date_to_date,
    plain_time_from_time,
    plain_time_to_time,
    zoned_from_datetime,
    zoned_to_datetime,
)


class DurationTest(unittest.TestCase):
    def test_construct_parse_and_to_dict(self) -> None:
        d = Duration(years=1, months=2, days=3, hours=4, minutes=5, seconds=6)
        self.assertEqual(str(d), "P1Y2M3DT4H5M6S")
        self.assertEqual(d.sign, 1)
        self.assertFalse(d.blank)
        self.assertEqual(
            d.to_dict(),
            {
                "years": 1,
                "months": 2,
                "weeks": 0,
                "days": 3,
                "hours": 4,
                "minutes": 5,
                "seconds": 6,
                "milliseconds": 0,
                "microseconds": 0,
                "nanoseconds": 0,
            },
        )
        self.assertEqual(Duration.from_str("P1Y2M3DT4H5M6S"), d)

    def test_blank_and_negation(self) -> None:
        zero = Duration()
        self.assertTrue(zero.blank)
        self.assertEqual(zero.sign, 0)
        self.assertEqual(
            zero.to_dict(),
            {
                "years": 0,
                "months": 0,
                "weeks": 0,
                "days": 0,
                "hours": 0,
                "minutes": 0,
                "seconds": 0,
                "milliseconds": 0,
                "microseconds": 0,
                "nanoseconds": 0,
            },
        )

        neg = -Duration(hours=2, minutes=30)
        self.assertEqual(neg.sign, -1)
        self.assertEqual(str(neg), "-PT2H30M")
        self.assertEqual(abs(neg), Duration(hours=2, minutes=30))

    def test_arithmetic_round_and_total(self) -> None:
        d = Duration(seconds=3661)
        rounded = d.round(largest_unit="hour", smallest_unit="minute", rounding_mode="halfExpand")
        self.assertEqual(rounded, Duration(hours=1, minutes=1))
        self.assertAlmostEqual(d.total("minute"), 61.016666666666666, places=6)

        summed = Duration(hours=1).add(Duration(minutes=30))
        self.assertEqual(summed, Duration(hours=1, minutes=30))
        self.assertEqual(Duration.compare(Duration(minutes=60), Duration(hours=1)), 0)

    def test_mixed_sign_raises(self) -> None:
        with self.assertRaises(ValueError):
            Duration(hours=1, minutes=-1)

    def test_timedelta_interop(self) -> None:
        td = timedelta(days=2, hours=3, minutes=4, seconds=5, microseconds=6007)
        d = duration_from_timedelta(td)
        self.assertEqual(d, Duration(days=2, hours=3, minutes=4, seconds=5, milliseconds=6, microseconds=7))
        self.assertEqual(duration_to_timedelta(d), td)

        neg_td = timedelta(hours=-1, minutes=-30)
        self.assertEqual(duration_to_timedelta(duration_from_timedelta(neg_td)), neg_td)

        with self.assertRaises(ValueError):
            duration_to_timedelta(Duration(months=1))


class InstantTest(unittest.TestCase):
    def test_parse_arithmetic_and_zoned(self) -> None:
        i1 = Instant.from_str("2026-03-08T06:30:00Z")
        i2 = i1.add(Duration(hours=2))
        self.assertEqual(i2.since(i1, largest_unit="hour"), Duration(hours=2))
        self.assertEqual(i1.until(i2, largest_unit="minute"), Duration(minutes=120))
        self.assertLess(i1, i2)
        self.assertEqual(Instant.compare(i1, i2), -1)

        zdt = i1.to_zoned_date_time_iso("America/New_York")
        self.assertEqual(zdt.hour, 1)
        self.assertEqual(zdt.offset, "-05:00")

    def test_datetime_interop(self) -> None:
        dt = datetime(2026, 6, 15, 12, 34, 56, 789000, tzinfo=timezone.utc)
        inst = instant_from_datetime(dt)
        self.assertEqual(instant_to_datetime(inst), dt)
        with self.assertRaises(ValueError):
            instant_from_datetime(datetime(2026, 6, 15, 12, 0))


class PlainTypesTest(unittest.TestCase):
    def test_plain_date_and_calendars(self) -> None:
        d = PlainDate(2026, 1, 31)
        self.assertEqual(str(d), "2026-01-31")
        self.assertEqual(d.add(Duration(months=1)), PlainDate(2026, 2, 28))
        self.assertEqual(
            d.until(PlainDate(2027, 4, 15), largest_unit="year"),
            Duration(years=1, months=2, days=15),
        )
        jp = d.with_calendar("japanese")
        self.assertEqual(jp.calendar_id, "japanese")
        self.assertEqual(jp.era, "reiwa")
        self.assertEqual(jp.era_year, 8)
        self.assertEqual(plain_date_to_date(plain_date_from_date(date(2026, 5, 1))), date(2026, 5, 1))

    def test_plain_time(self) -> None:
        t = PlainTime.from_str("14:30:45.123456789")
        self.assertEqual(t.hour, 14)
        self.assertEqual(t.nanosecond, 789)
        self.assertEqual(t.round("minute", rounding_mode="halfExpand"), PlainTime(14, 31))
        self.assertEqual(plain_time_to_time(plain_time_from_time(time(9, 15, 30, 500))), time(9, 15, 30, 500))

    def test_plain_date_time(self) -> None:
        dt = PlainDateTime.from_str("2026-03-08T01:30:00")
        zdt = dt.to_zoned_date_time("America/New_York")
        self.assertEqual(zdt.offset, "-05:00")
        py_dt = datetime(2026, 3, 8, 1, 30, 0, 123456)
        self.assertEqual(plain_date_time_to_datetime(plain_date_time_from_datetime(py_dt)), py_dt)

    def test_plain_year_month_and_month_day(self) -> None:
        ym = PlainYearMonth(2026, 2)
        self.assertEqual(ym.days_in_month, 28)
        self.assertEqual(ym.add(Duration(months=1)), PlainYearMonth(2026, 3))
        self.assertEqual(ym.to_plain_date(15), PlainDate(2026, 2, 15))

        md = PlainMonthDay(12, 25)
        self.assertEqual(str(md), "12-25")
        self.assertEqual(md.to_plain_date(2026), PlainDate(2026, 12, 25))


class ZonedDateTimeTest(unittest.TestCase):
    def test_dst_spring_forward_and_transition(self) -> None:
        # 2026-03-08 is US DST spring-forward in America/New_York (23-hour day)
        before = ZonedDateTime.from_str("2026-03-08T01:30:00-05:00[America/New_York]")
        self.assertEqual(before.hours_in_day, 23.0)
        after = before.add(Duration(hours=1))
        self.assertEqual(after.hour, 3)
        self.assertEqual(after.offset, "-04:00")

        nxt = before.get_time_zone_transition("next")
        self.assertIsNotNone(nxt)
        assert nxt is not None
        self.assertEqual(nxt.hour, 3)
        self.assertEqual(nxt.minute, 0)

    def test_with_time_zone_and_datetime_interop(self) -> None:
        ny = ZonedDateTime.from_str("2026-07-04T12:00:00-04:00[America/New_York]")
        tokyo = ny.with_time_zone("Asia/Tokyo")
        self.assertEqual(tokyo.hour, 1)
        self.assertEqual(tokyo.day, 5)
        self.assertEqual(tokyo.offset, "+09:00")

        fixed_dt = datetime(2026, 7, 4, 12, 0, 0, tzinfo=timezone(timedelta(hours=-4)))
        self.assertEqual(zoned_to_datetime(zoned_from_datetime(fixed_dt)), fixed_dt)

        try:
            ny_tz = ZoneInfo("America/New_York")
        except ZoneInfoNotFoundError:
            return
        py_dt = datetime(2026, 7, 4, 12, 0, 0, tzinfo=ny_tz)
        roundtrip = zoned_to_datetime(zoned_from_datetime(py_dt))
        self.assertEqual(roundtrip, py_dt)
        self.assertEqual(str(roundtrip.tzinfo), "America/New_York")


class NowTest(unittest.TestCase):
    def test_now_methods(self) -> None:
        inst = Now.instant()
        self.assertGreater(inst.epoch_milliseconds, 1_700_000_000_000)
        zdt = Now.zoned_date_time_iso("UTC")
        self.assertEqual(zdt.time_zone_id, "UTC")
        self.assertIsInstance(Now.plain_date_iso("UTC"), PlainDate)
        self.assertIsInstance(Now.plain_time_iso("UTC"), PlainTime)
        self.assertIsInstance(Now.plain_date_time_iso("UTC"), PlainDateTime)
        self.assertTrue(len(Now.time_zone_id()) > 0)


if __name__ == "__main__":
    unittest.main()
