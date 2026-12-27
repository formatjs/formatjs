# py-intl-temporal

TC39 Temporal date, time, duration, calendar, and time-zone primitives for Python, backed by FormatJS's Rust `formatjs_temporal` core with compiled IANA time-zone and calendar data.

## Usage

```python
from temporal import Duration, Instant, Now, PlainDate, ZonedDateTime

meeting = ZonedDateTime.from_str("2026-03-08T01:30-05:00[America/New_York]")
later = meeting.add(Duration(hours=2))
diff = later.since(meeting, largest_unit="year", smallest_unit="minute")
print(diff, diff.to_dict())
```

### Interop with `py-intl`

`Duration.to_dict()` returns a mapping compatible with `py-intl`'s `Intl.format_duration()`:

```python
from intl import Intl
from temporal import ZonedDateTime

start = ZonedDateTime.from_str("2025-01-15T10:00:00Z[UTC]")
end = ZonedDateTime.from_str("2026-03-20T14:30:00Z[UTC]")
delta = end.since(start, largest_unit="year", smallest_unit="hour", rounding_mode="halfExpand")

intl = Intl(["en-US"], "en-US", {"en-US": {}})
print(intl.format_duration(delta.to_dict(), style="long"))
# 1 year, 2 months, 5 days, 5 hours
```
