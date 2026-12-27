# py_intl

Python bindings for FormatJS's high-level Rust internationalization runtime.

Prebuilt wheels bundle all CLDR locales and support CPython 3.12+ on Windows
x64, Linux x64/arm64 (manylinux 2.28), and macOS x64/arm64.

```sh
python -m pip install py_intl
```

```python
from datetime import date

from intl import Intl, IntlError, define_message

errors: list[IntlError] = []
intl = Intl(
    ["fr-CA", "fr"],
    "en",
    {"fr": {"hello": "Bonjour"}, "en": {}},
    on_error=errors.append,
)
assert intl.format_message("hello", default_message="Hello") == "Bonjour"

# IDs are optional and generated from the descriptor.
assert intl.format_message(default_message="Welcome") == "Welcome"

greeting = define_message(default_message="Hello, {name}!")
assert intl.format_message(greeting, values={"name": "Ada"}) == "Hello, Ada!"

created = define_message(default_message="Created {value, date, medium}")
assert intl.format_message(created, values={"value": date(2024, 1, 2)}) == "Created Jan 2, 2024"
```

Use the `Intl` instance negotiated for the current request. Generated IDs are
locale-independent. `on_error` receives recovered missing-translation and
formatting errors while `format_message` continues through FormatJS fallback.

Message arguments use the same formatters as the methods below, so
`{v, number, ::currency/USD}` matches `format_number` with those options.
Timezone-aware datetimes convert to the instance's `time_zone`:

```python
from datetime import datetime, timezone

intl = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone="America/New_York")
starts = define_message(default_message="Starts {value, time, ::HHmm}")
value = datetime(2024, 1, 2, 15, 30, tzinfo=timezone.utc)
assert intl.format_message(starts, values={"value": value}) == "Starts 10:30"
```

## Formatting values

`Intl` also exposes the standalone ECMA-402 formatters using the instance's
negotiated locale (and optional default `time_zone`):

```python
from datetime import date, datetime, time, timedelta, timezone

intl = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone="America/New_York")

intl.format_number(19.99, style="currency", currency="USD")          # "$19.99"
intl.format_number_to_parts(1234.5, style="currency", currency="USD")
intl.format_date(date(2024, 1, 2), date_style="medium")              # "Jan 2, 2024"
intl.format_date_to_parts(date(2024, 1, 2), year="numeric", month="short", day="numeric")
intl.format_time(datetime(2024, 1, 2, 15, 30, tzinfo=timezone.utc))  # "10:30 AM"
intl.format_time(time(14, 30))                                        # "2:30 PM"
intl.format_time_to_parts(datetime(2024, 1, 2, 15, 30, tzinfo=timezone.utc))
intl.format_date_time_range(date(2024, 1, 2), date(2024, 1, 5), date_style="medium")
intl.format_relative_time(-1, "day", numeric="auto")                 # "yesterday"
intl.format_plural(2, type="ordinal")                                # "two"
intl.format_list(["A", "B", "C"])                                    # "A, B, and C"
intl.format_list_to_parts(["A", "B"])
intl.format_display_name("US", type="region")                        # "United States"
intl.format_duration(timedelta(hours=1, minutes=30), style="short")  # "1 hr, 30 min"
intl.format_duration_to_parts({"hours": 1, "minutes": 30}, style="short")
```

In these formatters and in `format_message`, a `date` or naive `datetime` has no
time zone, so it formats with the fields it holds whatever the `time_zone`. So does
a `time`, which `format_message` does not accept. Timezone-aware datetimes and epoch
milliseconds are instants and convert to the instance's `time_zone`, or the host's
when it is not set.

Asking a `date` for only time fields, or a `time` for only date fields, raises
`ValueError`; in a message, a time argument shows a `date` as midnight. A `time` with
`tzinfo` also raises `ValueError`, because converting it needs a date: use an aware
`datetime` instead. Both ends of a range must be the same kind: `date`, `time`, naive
`datetime`, or instant.

`format_number`, `format_number_to_parts`, and `format_plural` accept `Decimal` and
integers of any size without rounding through a float. `format_message` does not:
it formats a `Decimal` or an integer outside 64 bits as a float, and an integer
too large for a float raises `TypeError`. To keep every digit in a message, pass the
output of `format_number` as a string value.

Unicode keywords on the requested locale apply to every formatter. For example,
`ar-EG-u-nu-latn` uses Latin digits and `en-US-u-hc-h23` a 24-hour clock. They do
not affect which catalog is chosen, and formatter options override them.

## Reusing catalogs

Build a `MessageCatalog` once, then share it across request-scoped `Intl` instances:

```python
from intl import Intl, MessageCatalog

catalog = MessageCatalog({"fr": {"hello": "Bonjour"}, "en": {"hello": "Hello"}})
intl = Intl(["fr-CA"], "en", catalog)
assert intl.format_message("hello") == "Bonjour"
assert catalog.negotiate(["fr-CA"], "en") == "fr"
```

`MessageCatalog` takes an immutable snapshot, normalizes locale keys, and converts
messages to native storage once. Later changes to the input mapping have no effect.
`MessageCatalog` and `Intl` instances can both be shared across threads. Each
`Intl` keeps its own error callback, which runs on the thread that called
`format_message`, so a callback on a shared instance must be thread-safe.
Passing a mapping to `Intl` remains supported and converts it on every
construction. Message compilation stays lazy and uses the shared process-wide
cache with either input.

Compare construction costs with
`bazel run -c opt //python/intl:constructor_bench`.

## Generated message contracts

Generate typed Python wrappers from a FormatJS source catalog:

```json
{
  "cart.total": {"defaultMessage": "{count, plural, other {# items}}"},
  "cart.empty": {"defaultMessage": "Your cart is empty"}
}
```

```sh
python -m intl.codegen en.json --out messages.py
```

Keep both generated files: `messages.py` supplies runtime wrappers;
`messages.pyi` supplies message-specific `TypedDict` contracts. The stub uses
`typing_extensions.ReadOnly` for Python 3.12 compatibility. The wrappers add
no runtime dependency on typing_extensions.

```python
from messages import cart_total, cart_empty

cart_total(intl, values={"count": 2})
cart_empty(intl)

# Type errors:
cart_total(intl)
cart_total(intl, values={"count": "two"})
```

Names derive from catalog IDs by replacing punctuation with underscores;
leading digits and Python keywords receive a `message_` prefix. Collisions
are rejected. String catalogs and descriptors with `defaultMessage` and an
optional string `description` are supported.

Contracts come from the Rust ICU parser, including apostrophe escapes and every
nested branch. Numbers/plurals require `int | float`; dates/times accept
`date | datetime | int | float`. Repeated arguments must satisfy every role.
All contract fields are required and readonly to the type checker. Empty messages
allow omitted values. Runtime dictionaries are not frozen.

Python's type system treats `bool` as an `int`, so static numeric checks cannot
exclude booleans. Runtime formatting still checks values and translated messages.
Rich tags are rejected during generation because Python Intl has no rich callback
API. Raw `Intl.format_message` calls keep their existing dynamic interface;
use the generated wrappers for per-message checks. Generate from source catalogs,
not independently from each translation.

## Currency and territory utilities

`intl.utils` exposes CLDR currency and territory helpers backed by the same
compiled data shipped in the wheel:

```python
from datetime import date
from intl.utils import (
    currency_digits,
    currency_minor_scale,
    default_currency,
    territory_currencies,
)

currency_digits("USD")            # 2 (CLDR fraction digits)
currency_digits("IDR")            # 0
currency_digits("TWD", cash=True) # 0 (CLDR cash rounding digits)
currency_minor_scale("KWD")       # 1000 (10 ** currency_digits("KWD"))
default_currency("JP")            # "JPY"
territory_currencies("DE", start_date=date(1995, 1, 1), end_date=date(1995, 12, 31))  # ["DEM"]
```
