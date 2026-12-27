import ast
import asyncio
import base64
import hashlib
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from dataclasses import FrozenInstanceError
from datetime import date, datetime, time, timedelta, timezone, tzinfo
from decimal import Decimal
from pathlib import Path
from threading import Barrier

import intl
from intl import (
    Intl,
    IntlError,
    IntlErrorCode,
    MessageCatalog,
    MessageDescriptor,
    MessageSource,
    define_message,
    negotiate,
)


def assert_raises(
    error_type: type[Exception],
    expected_message: str,
    callback: Callable[[], object],
) -> None:
    try:
        callback()
    except error_type as error:
        assert expected_message in str(error)
    else:
        raise AssertionError(f"expected {error_type.__name__}")


def test_negotiates_locale() -> None:
    assert negotiate(["fr-CA", "fr"], "en", ["en", "fr"]) == "fr"


def test_shared_catalog_preserves_fallback_and_errors() -> None:
    messages = {
        "en-us": {"hello": "Hello", "missing": "English", "broken": "Safe"},
        "de-de": {"hello": "Hallo", "broken": "{broken"},
        "de": {"missing": "Parent"},
        "zh-Hant": {"hello": "Traditional"},
    }
    catalog = MessageCatalog(messages)
    for requested, expected in [
        ("de-DE", "de-DE"), ("zh-TW", "zh-Hant"), ("mk-MK", "en-US")
    ]:
        assert catalog.negotiate([requested], "en-US") == expected
        recorded = []
        for source in (messages, catalog):
            errors: list[IntlError] = []
            runtime = Intl([requested], "en-US", source, on_error=errors.append)
            assert runtime.locale == expected
            outputs = [
                runtime.format_message(key, default_message="Descriptor")
                for key in ("hello", "missing", "broken", "absent")
            ]
            assert outputs[1:] == ["English", "Safe", "Descriptor"]
            recorded.append(
                (outputs, [(e.code, e.source, e.locale, e.message) for e in errors])
            )
        assert recorded[0] == recorded[1]


def test_shared_catalog_is_an_immutable_snapshot() -> None:
    messages = {"en": {"hello": "Hello"}}
    catalog = MessageCatalog(messages)
    messages["en"]["hello"] = "Changed"
    messages.clear()
    assert_raises(
        FrozenInstanceError, "cannot assign", lambda: setattr(catalog, "_native", None)
    )
    runtime = Intl(["en"], "en", catalog)
    del catalog
    assert runtime.format_message("hello") == "Hello"


def test_shared_catalog_supports_thread_local_formatters() -> None:
    catalog = MessageCatalog({"en": {"hello": "Hello"}, "fr": {"hello": "Bonjour"}})
    main_errors: list[IntlError] = []
    main = Intl(["en"], "en", catalog, on_error=main_errors.append)

    def format_on_worker(locale: str) -> tuple[str, int]:
        errors: list[IntlError] = []
        runtime = Intl([locale], "en", catalog, on_error=errors.append)
        assert catalog.negotiate([locale], "en") == locale
        runtime.format_message("missing")
        return runtime.format_message("hello"), len(errors)

    with ThreadPoolExecutor(max_workers=4) as executor:
        assert list(executor.map(format_on_worker, ["en", "fr"] * 8)) == [
            ("Hello", 1), ("Bonjour", 1)
        ] * 8
    assert main.format_message("hello") == "Hello"
    assert main_errors == []


def shared_intl_and_formatter() -> tuple[Intl, Callable[[int], tuple[str, ...]]]:
    runtime = Intl(
        ["fr"],
        "en",
        {"en": {}, "fr": {"tasks": "{count, plural, one {# tâche} other {# tâches}}"}},
    )

    def format_all(count: int) -> tuple[str, ...]:
        return (
            runtime.format_message("tasks", values={"count": count}),
            runtime.format_date(date(2024, 1, count), date_style="long"),
            runtime.format_number(count + 0.5),
            runtime.format_plural(count),
        )

    return runtime, format_all


def expected_formats(count: int) -> tuple[str, ...]:
    return (
        f"{count} tâches", f"{count} janvier 2024", f"{count},5", "other"
    )


def test_intl_is_shared_across_thread_pool() -> None:
    runtime, format_all = shared_intl_and_formatter()
    barrier = Barrier(4)

    def format_on_worker(count: int) -> tuple[str, ...]:
        # Every worker must hold the instance at once, so none runs them all.
        barrier.wait(timeout=30)
        return format_all(count)

    counts = range(2, 26)
    with ThreadPoolExecutor(max_workers=4) as executor:
        assert list(executor.map(format_on_worker, counts)) == [
            expected_formats(count) for count in counts
        ]
    assert format_all(2) == expected_formats(2)
    assert runtime.locale == "fr"


def test_intl_is_shared_across_asyncio_to_thread() -> None:
    _, format_all = shared_intl_and_formatter()
    counts = range(2, 26)

    async def format_concurrently() -> list[tuple[str, ...]]:
        return await asyncio.gather(
            *(asyncio.to_thread(format_all, count) for count in counts)
        )

    assert asyncio.run(format_concurrently()) == [
        expected_formats(count) for count in counts
    ]


def test_shared_intl_raises_callback_errors_on_the_calling_thread() -> None:
    barrier = Barrier(4)

    def reject(error: IntlError) -> None:
        # Overlap the callbacks so a misrouted exception would reach another caller.
        barrier.wait(timeout=30)
        raise RuntimeError(error.descriptor.id)

    runtime = Intl(["fr"], "en", {"en": {}, "fr": {}}, on_error=reject)

    def format_missing(message_id: str) -> str:
        try:
            runtime.format_message(message_id, default_message="Fallback")
        except RuntimeError as error:
            return str(error)
        raise AssertionError("on_error exception should propagate")

    ids = [f"missing-{index}" for index in range(24)]
    with ThreadPoolExecutor(max_workers=4) as executor:
        assert list(executor.map(format_missing, ids)) == ids


def test_shared_catalog_validates_locales_without_compiling_messages() -> None:
    assert_raises(
        ValueError, "Invalid locale", lambda: MessageCatalog({"not_a_locale!": {}})
    )
    catalog = MessageCatalog({"fr": {"broken": "{broken"}})
    assert_raises(
        ValueError,
        "Default locale has no translation catalog",
        lambda: Intl(["fr"], "en", catalog),
    )
    errors: list[IntlError] = []
    runtime = Intl(["fr"], "fr", catalog, on_error=errors.append)
    assert errors == []
    assert runtime.format_message("broken", default_message="Safe") == "Safe"
    assert [error.code for error in errors] == [IntlErrorCode.FORMAT_ERROR]


def test_formats_translation_and_fallback() -> None:
    generated_id = base64.b64encode(
        hashlib.sha512(b"Welcome#Home title").digest()
    ).decode()[:10]
    runtime = Intl(
        ["fr-CA", "fr"],
        "en",
        {
            "en": {"tasks": "{count, plural, one {# task} other {# tasks}}"},
            "fr": {
                "tasks": "{count, plural, one {# tâche} other {# tâches}}",
                generated_id: "Bienvenue",
            },
        },
    )
    assert runtime.locale == "fr"
    assert runtime.format_message("tasks", values={"count": 2}) == "2 tâches"
    assert (
        runtime.format_message(
            MessageDescriptor(
                id="tasks",
                default_message="{count, plural, one {# task} other {# tasks}}",
            ),
            values={"count": 2},
        )
        == "2 tâches"
    )
    assert runtime.format_message("missing", default_message="Fallback") == "Fallback"
    assert (
        runtime.format_message(
            default_message="Welcome",
            description="Home title",
        )
        == "Bienvenue"
    )
    descriptor = define_message(
        default_message="Welcome",
        description="Home title",
    )
    assert runtime.format_message(descriptor) == "Bienvenue"
    assert descriptor.id == generated_id

def test_reports_fallback_and_formats_python_dates() -> None:
    errors: list[IntlError] = []
    runtime = Intl(["fr"], "en", {"en": {}, "fr": {}}, on_error=errors.append)

    assert runtime.format_message("missing", default_message="Fallback") == "Fallback"
    assert len(errors) == 1
    assert errors[0].code == IntlErrorCode.MISSING_TRANSLATION
    assert errors[0].descriptor.id == "missing"
    assert errors[0].locale == "fr"
    assert errors[0].source == MessageSource.TRANSLATION

    errors.clear()
    broken = Intl(
        ["fr"],
        "en",
        {"en": {}, "fr": {"broken": "{broken"}},
        on_error=errors.append,
    )
    assert broken.format_message("broken", default_message="Safe") == "Safe"
    assert len(errors) == 1
    assert errors[0].code == IntlErrorCode.FORMAT_ERROR
    assert errors[0].source == MessageSource.TRANSLATION

    def reject_fallback(_error: IntlError) -> None:
        raise RuntimeError("fallback rejected")

    strict = Intl(["fr"], "en", {"en": {}, "fr": {}}, on_error=reject_fallback)
    try:
        strict.format_message("missing", default_message="Fallback")
    except RuntimeError as error:
        assert str(error) == "fallback rejected"
    else:
        raise AssertionError("on_error exception should propagate")

    english = Intl(["en"], "en", {"en": {}})
    message = MessageDescriptor(
        id="created",
        default_message="Created {value, date, medium}",
    )
    assert english.format_message(message, values={"value": date(2024, 1, 2)}) == (
        "Created Jan 2, 2024"
    )
    assert english.format_message(
        message, values={"value": datetime(2024, 1, 2, 3, 4, 5)}
    ) == ("Created Jan 2, 2024")


def test_formats_arguments_selects_and_plurals() -> None:
    runtime = Intl(
        ["en"],
        "en",
        {
            "en": {
                "greeting": "Hello, {name}!",
                "role": "{role, select, admin {Administrator} other {User}}",
                "tasks": "{count, plural, =0 {No tasks} one {# task} other {# tasks}}",
            }
        },
    )

    assert runtime.format_message("greeting", values={"name": "Ada"}) == "Hello, Ada!"
    assert runtime.format_message("role", values={"role": "admin"}) == "Administrator"
    assert runtime.format_message("role", values={"role": "member"}) == "User"
    assert runtime.format_message("tasks", values={"count": 0}) == "No tasks"
    assert runtime.format_message("tasks", values={"count": 1}) == "1 task"
    assert runtime.format_message("tasks", values={"count": 4}) == "4 tasks"


def test_falls_back_across_catalogs_and_descriptor() -> None:
    errors: list[IntlError] = []
    runtime = Intl(
        ["fr"],
        "en",
        {
            "fr": {"syntax": "{broken"},
            "en": {
                "syntax": "English fallback",
                "catalog-broken": "{broken",
            },
        },
        on_error=errors.append,
    )

    assert runtime.format_message("syntax", default_message="Descriptor fallback") == (
        "English fallback"
    )
    assert [(error.code, error.source, error.locale) for error in errors] == [
        (IntlErrorCode.FORMAT_ERROR, MessageSource.TRANSLATION, "fr")
    ]

    errors.clear()
    assert runtime.format_message(
        "catalog-broken", default_message="Descriptor fallback"
    ) == ("Descriptor fallback")
    assert [(error.code, error.source, error.locale) for error in errors] == [
        (IntlErrorCode.MISSING_TRANSLATION, MessageSource.TRANSLATION, "fr"),
        (IntlErrorCode.FORMAT_ERROR, MessageSource.DEFAULT_CATALOG, "en"),
    ]


def test_returns_verbatim_translation_after_all_formatting_fails() -> None:
    errors: list[IntlError] = []
    runtime = Intl(
        ["fr"],
        "en",
        {
            "fr": {"missing-value": "Traduction {name}"},
            "en": {"missing-value": "Catalog {name}"},
        },
        on_error=errors.append,
    )

    assert runtime.format_message(
        "missing-value", default_message="Default {name}"
    ) == ("Traduction {name}")
    assert [error.code for error in errors] == [IntlErrorCode.FORMAT_ERROR] * 3
    assert [error.source for error in errors] == [
        MessageSource.TRANSLATION,
        MessageSource.DEFAULT_CATALOG,
        MessageSource.DEFAULT_MESSAGE,
    ]


def test_handles_missing_and_empty_messages() -> None:
    errors: list[IntlError] = []
    runtime = Intl(
        ["fr"],
        "en",
        {"fr": {"empty": ""}, "en": {"empty": "English fallback"}},
        on_error=errors.append,
    )

    assert runtime.format_message("missing") == "missing"
    assert runtime.format_message("empty", default_message="Descriptor fallback") == (
        "English fallback"
    )
    assert [error.code for error in errors] == [
        IntlErrorCode.MISSING_TRANSLATION,
        IntlErrorCode.MISSING_TRANSLATION,
    ]

    default_errors: list[IntlError] = []
    default_runtime = Intl(
        ["en"], "en", {"en": {}}, on_error=default_errors.append
    )
    assert default_runtime.format_message("missing", default_message="Fallback") == "Fallback"
    assert default_errors == []


def test_formats_standalone_weekdays() -> None:
    for locale, skeleton, expected in [
        ("de", "EEE", "Do"),
        ("de", "EEEE", "Donnerstag"),
        ("de", "EEEEE", "D"),
        ("fi", "EEE", "to"),
        ("fi", "EEEE", "torstai"),
        ("fi", "EEEEE", "T"),
    ]:
        message = "{d, date, ::" + skeleton + "}"
        errors: list[IntlError] = []
        runtime = Intl(
            [locale], "en", {locale: {"weekday": message}, "en": {}},
            on_error=errors.append,
        )
        assert runtime.format_message(
            "weekday", values={"d": date(2026, 1, 1)}
        ) == expected
        assert errors == []


def test_rejects_invalid_calls_and_values() -> None:
    runtime = Intl(["en"], "en", {"en": {}})
    descriptor = MessageDescriptor(id="message", default_message="Message")

    assert_raises(
        ValueError,
        "default_message is required when id is omitted",
        runtime.format_message,
    )
    assert_raises(
        TypeError,
        "id was provided twice",
        lambda: runtime.format_message("first", id="second"),
    )
    assert_raises(
        TypeError,
        "descriptor fields cannot be combined with a descriptor",
        lambda: runtime.format_message(descriptor, default_message="Other"),
    )
    assert_raises(
        TypeError,
        "message values must be str, bool, int, float, date, datetime, or None",
        lambda: runtime.format_message(
            "message", values={"unsupported": object()}  # type: ignore[dict-item]
        ),
    )


def test_format_number_and_parts() -> None:
    en = Intl(["en-US"], "en-US", {"en-US": {}})
    de = Intl(["de-DE"], "en-US", {"en-US": {}, "de-DE": {}})

    assert en.format_number(1234567.89) == "1,234,567.89"
    assert de.format_number(1234567.89) == "1.234.567,89"
    assert en.format_number(19.99, style="currency", currency="USD") == "$19.99"
    assert en.format_number(0.256, style="percent", maximum_fraction_digits=1) == "25.6%"
    assert en.format_number(1500, style="unit", unit="meter", unit_display="long") == "1,500 meters"
    assert en.format_number(1200, notation="compact") == "1.2K"
    assert en.format_number("1234.50", minimum_fraction_digits=2) == "1,234.50"
    assert en.format_number(10**25, use_grouping=False) == "10000000000000000000000000"
    assert en.format_number(-0.0) == "-0"
    assert en.format_number(float("nan")) == "NaN"
    assert en.format_number(float("inf")) == "∞"

    parts = en.format_number_to_parts(1234.5, style="currency", currency="USD")
    assert parts == [
        {"type": "currency", "value": "$"},
        {"type": "integer", "value": "1"},
        {"type": "group", "value": ","},
        {"type": "integer", "value": "234"},
        {"type": "decimal", "value": "."},
        {"type": "fraction", "value": "50"},
    ]

    assert_raises(TypeError, "not bool", lambda: en.format_number(True))
    assert_raises(ValueError, "currency", lambda: en.format_number(1, style="currency"))


def test_decimal_and_big_int_keep_every_digit() -> None:
    en = Intl(["en-US"], "en-US", {"en-US": {}})
    for value, expected in [
        (Decimal("12345678901234567890.123456789"), "12,345,678,901,234,567,890.123456789"),
        (Decimal("0.1000000000000000000000001"), "0.1000000000000000000000001"),
        (Decimal("1E+3"), "1,000"),
        (Decimal("-1.5E-7"), "-0.00000015"),
        (Decimal("0E-10"), "0"),
        (Decimal("-0"), "-0"),
        (Decimal("NaN"), "NaN"),
        (Decimal("-NaN123"), "NaN"),
        (Decimal("sNaN"), "NaN"),
        (Decimal("Infinity"), "\u221e"),
        (Decimal("-Infinity"), "-\u221e"),
        (2**64, "18,446,744,073,709,551,616"),
        (-(2**64) - 1, "-18,446,744,073,709,551,617"),
    ]:
        assert en.format_number(value, maximum_fraction_digits=30) == expected, value
        parts = en.format_number_to_parts(value, maximum_fraction_digits=30)
        assert "".join(part["value"] for part in parts) == expected, value

    # Beyond the range of a float.
    for value in (10**400, Decimal("1E+400")):
        assert en.format_number(value, use_grouping=False) == "1" + "0" * 400
    # The nearest float is just below the tie and would round down.
    assert en.format_number(Decimal("1.005"), style="currency", currency="USD") == "$1.01"

    assert en.format_plural(Decimal("1")) == "one"
    assert en.format_plural(Decimal("1E+3")) == "other"
    assert en.format_plural(Decimal("NaN")) == "other"
    assert en.format_plural(Decimal("-Infinity")) == "other"
    # As a float, 2**64 + 5 would end in 6 and select "other".
    assert en.format_plural(2**64 + 5, type="ordinal") == "one"
    assert en.format_plural(Decimal(2**64 + 5), type="ordinal") == "one"
    assert en.format_plural(10**400 + 1, type="ordinal") == "one"

    for value in (Decimal("1E+999999999"), Decimal("1E-999999999")):
        for method in (en.format_number, en.format_number_to_parts, en.format_plural):
            assert_raises(ValueError, "exponent is out of range", lambda: method(value))

    # Messages format numbers as 64-bit values, so exact text goes in as a string.
    for value in (2**64 + 1, Decimal(2**64 + 1)):
        assert en.format_message(default_message="{n, number}", values={"n": value}) == (
            "18,446,744,073,709,552,000"
        )
    assert_raises(
        TypeError,
        "",
        lambda: en.format_message(default_message="{n, number}", values={"n": 10**400}),
    )
    assert en.format_message(
        default_message="Total: {total}", values={"total": en.format_number(2**64)}
    ) == "Total: 18,446,744,073,709,551,616"


def test_unicode_locale_keywords_reach_formatters() -> None:
    messages = {"en-US": {}, "ar-EG": {"n": "{n, number}"}, "th": {}}

    arabic = Intl(["ar-EG"], "en-US", messages)
    latin = Intl(["ar-EG-u-nu-latn"], "en-US", messages)
    assert latin.locale == "ar-EG-u-nu-latn"
    assert arabic.format_number(123) == "\u0661\u0662\u0663"
    assert latin.format_number(123) == "123"
    assert arabic.format_message("n", values={"n": 123}) == "\u0661\u0662\u0663"
    assert latin.format_message("n", values={"n": 123}) == "123"
    assert latin.format_number(123, numbering_system="arab") == "\u0661\u0662\u0663"
    # Formatters without Unicode keywords still find their data.
    assert latin.format_plural(2) == "two"
    assert latin.format_list(["a", "b"]) == arabic.format_list(["a", "b"])
    assert latin.format_display_name("US", type="region") == arabic.format_display_name(
        "US", type="region"
    )
    assert latin.format_duration({"hours": 3}).startswith("3")
    assert "3" in latin.format_relative_time(-3, "day")

    errors: list[IntlError] = []
    catalog = MessageCatalog(messages)
    h23 = Intl(["en-US-u-hc-h23"], "en-US", catalog, on_error=errors.append)
    moment = datetime(2024, 1, 2, 15, 30)
    assert h23.locale == "en-US-u-hc-h23"
    assert h23.format_time(moment) == "15:30"
    assert h23.format_time(moment, hour_cycle="h12") == "3:30\u202fPM"
    # The default locale's catalog is still the default, so nothing is missing.
    assert h23.format_message("time", default_message="{t, time, short}", values={"t": moment}) == (
        "15:30"
    )
    assert errors == []

    # Keywords follow the request that matched, and negotiation still returns catalog keys.
    assert Intl(["th-TH-u-nu-thai"], "en-US", catalog).locale == "th-u-nu-thai"
    assert Intl(["ja-u-nu-latn", "th"], "en-US", catalog).locale == "th"
    assert Intl(["ja-u-nu-latn"], "en-US", catalog).locale == "en-US"
    assert catalog.negotiate(["ar-EG-u-nu-latn"], "en-US") == "ar-EG"
    assert negotiate(["ar-EG-u-nu-latn"], "en", ["en", "ar-EG"]) == "ar-EG"

    # Unknown values are ignored rather than breaking formatting.
    unknown = Intl(["en-US-u-ca-bogus-hc-bogus-nu-bogus"], "en-US", catalog, on_error=errors.append)
    assert unknown.format_number(1234) == "1,234"
    assert unknown.format_time(moment, hour_cycle="h23") == "15:30"
    assert unknown.format_message(
        default_message="{n, number} {t, date, medium}", values={"n": 1234, "t": moment}
    ) == "1,234 Jan 2, 2024"
    assert errors == []


def test_stub_names_exist_at_runtime() -> None:
    stub = Path(intl.__file__).with_suffix(".pyi").read_text()
    names = set()
    for node in ast.parse(stub).body:
        if isinstance(node, ast.Assign):
            names.update(target.id for target in node.targets if isinstance(target, ast.Name))
        elif isinstance(node, (ast.ClassDef, ast.FunctionDef)):
            names.add(node.name)
    assert "RoundingMode" in names
    assert names == set(intl.__all__)

    # The stub is valid Python, so run it to compare each type with its runtime copy.
    declared: dict[str, object] = {"__name__": "intl"}
    exec(compile(stub, "__init__.pyi", "exec"), declared)
    for name in names:
        expected, actual = declared[name], getattr(intl, name)
        if hasattr(expected, "__required_keys__"):
            assert actual.__annotations__ == expected.__annotations__, name
            assert actual.__required_keys__ == expected.__required_keys__, name
        elif not callable(expected) or not hasattr(expected, "__module__") or (
            expected.__module__ != "intl"
        ):
            assert repr(actual) == repr(expected), name


def test_format_date_time_and_range() -> None:
    en = Intl(["en-US"], "en-US", {"en-US": {}})
    utc = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone="UTC")
    ny = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone="America/New_York")
    fr = Intl(["fr-FR"], "en-US", {"en-US": {}, "fr-FR": {}})

    assert ny.time_zone == "America/New_York"
    assert en.time_zone is None

    utc_dt = datetime(2024, 1, 2, 15, 30, 0, tzinfo=timezone.utc)
    naive_dt = datetime(2024, 1, 2, 15, 30, 0)
    plain_date = date(2024, 1, 2)
    epoch_ms = int(utc_dt.timestamp() * 1000)

    assert en.format_date(plain_date, date_style="medium") == "Jan 2, 2024"
    assert fr.format_date(plain_date, date_style="long") == "2 janvier 2024"
    assert utc.format_date(utc_dt, year="numeric", month="short", day="numeric") == "Jan 2, 2024"
    assert utc.format_date(epoch_ms, date_style="medium") == "Jan 2, 2024"

    date_parts = en.format_date_to_parts(plain_date, year="numeric", month="short", day="numeric")
    assert "".join(part["value"] for part in date_parts) == "Jan 2, 2024"
    assert any(part["type"] == "year" and part["value"] == "2024" for part in date_parts)

    # format_time defaults to numeric hour + minute when no time/style fields are passed.
    assert en.format_time(naive_dt, hour12=False) == "15:30"
    assert ny.format_time(utc_dt, hour12=False) == "10:30"
    assert ny.format_time(utc_dt, hour12=False, time_zone="Asia/Tokyo") == "00:30"

    time_parts = en.format_time_to_parts(naive_dt, hour12=False)
    assert "".join(part["value"] for part in time_parts) == "15:30"
    assert any(part["type"] == "hour" and part["value"] == "15" for part in time_parts)

    range_text = en.format_date_time_range(
        date(2024, 1, 2),
        date(2024, 1, 5),
        year="numeric",
        month="short",
        day="numeric",
    )
    assert "Jan" in range_text and "2" in range_text and "5" in range_text and "2024" in range_text

    assert_raises(TypeError, "not bool", lambda: en.format_date(True))
    assert_raises(
        ValueError,
        "time zone",
        lambda: Intl(["en-US"], "en-US", {"en-US": {}}, time_zone="Not/A_Zone"),
    )


def test_plain_dates_keep_their_day_in_every_zone() -> None:
    day = date(2024, 1, 2)
    for time_zone in (
        None, "America/New_York", "Pacific/Honolulu", "UTC", "Pacific/Kiritimati"
    ):
        runtime = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone=time_zone)
        assert runtime.format_date(day) == "1/2/2024", time_zone
        assert runtime.format_date(day, date_style="medium") == "Jan 2, 2024", time_zone
        assert runtime.format_date(day, weekday="long") == "Tuesday", time_zone
        parts = runtime.format_date_to_parts(day, date_style="medium")
        assert [part["value"] for part in parts if part["type"] != "literal"] == [
            "Jan", "2", "2024"
        ], time_zone
        assert runtime.format_date_time_range(
            day, date(2024, 1, 5), date_style="medium"
        ) == "Jan 2\u2009\u2013\u20095, 2024", time_zone
        assert runtime.format_message(
            default_message="{d, date, medium}", values={"d": day}
        ) == "Jan 2, 2024", time_zone

    ny = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone="America/New_York")
    assert ny.format_date(day, date_style="medium", time_zone="Pacific/Honolulu") == "Jan 2, 2024"
    assert ny.format_date(date(1, 1, 1), year="numeric", month="short", day="numeric") == "Jan 1, 1"
    assert ny.format_date(date(9999, 12, 31), date_style="medium") == "Dec 31, 9999"


def test_plain_dates_have_no_time_fields() -> None:
    ny = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone="America/New_York")
    day = date(2024, 1, 2)
    assert ny.format_date(day, date_style="medium", time_style="short") == "Jan 2, 2024"
    for callback in (
        lambda: ny.format_time(day),
        lambda: ny.format_time_to_parts(day),
        lambda: ny.format_date(day, time_style="short"),
        lambda: ny.format_date(day, hour="numeric"),
    ):
        assert_raises(ValueError, "do not overlap", callback)


def test_naive_datetimes_are_wall_clock_and_aware_are_instants() -> None:
    class NoOffset(tzinfo):
        def utcoffset(self, _value: datetime | None) -> None:
            return None

    naive = datetime(2024, 1, 2, 0, 30)
    aware = naive.replace(tzinfo=timezone.utc)
    for time_zone, instant_date, instant_time in (
        ("America/New_York", "Jan 1, 2024", "19:30"),
        ("UTC", "Jan 2, 2024", "00:30"),
        ("Pacific/Kiritimati", "Jan 2, 2024", "14:30"),
    ):
        runtime = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone=time_zone)
        for value, day, clock in (
            (naive, "Jan 2, 2024", "00:30"),
            (naive.replace(tzinfo=NoOffset()), "Jan 2, 2024", "00:30"),
            (aware, instant_date, instant_time),
            (int(aware.timestamp() * 1000), instant_date, instant_time),
            (aware.timestamp() * 1000, instant_date, instant_time),
        ):
            assert runtime.format_date(value, date_style="medium") == day, (time_zone, value, format_argument(runtime, ", date, medium", value))
            assert runtime.format_time(value, hour_cycle="h23") == clock, (time_zone, value)
            for parts, expected in (
                (runtime.format_date_to_parts(value, date_style="medium"), day),
                (runtime.format_time_to_parts(value, hour_cycle="h23"), clock),
            ):
                assert "".join(part["value"] for part in parts) == expected, (time_zone, value)
            assert runtime.format_date_time_range(value, value, date_style="medium") == day
        assert runtime.format_message(
            default_message="{d, date, medium}", values={"d": naive}
        ) == "Jan 2, 2024"

    ny = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone="America/New_York")
    # The default stays date-only, as it is for instants.
    assert ny.format_date(naive) == "1/2/2024"
    assert ny.format_date(aware) == "1/1/2024"
    # A naive datetime has no zone to name.
    assert ny.format_time(naive, hour_cycle="h23", time_zone_name="short") == "00:30"
    assert ny.format_time(aware, hour_cycle="h23", time_zone_name="short") == "19:30 EST"
    assert ny.format_time(
        naive.replace(microsecond=123456),
        hour_cycle="h23",
        minute="2-digit",
        second="2-digit",
        fractional_second_digits=3,
    ) == "30:00.123"


def test_plain_times_keep_their_clock_in_every_zone() -> None:
    clock = time(14, 30, 5, 123999)
    for time_zone in (None, "America/New_York", "UTC", "Pacific/Kiritimati"):
        runtime = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone=time_zone)
        assert runtime.format_time(clock, hour_cycle="h23") == "14:30", time_zone
        assert runtime.format_time(clock, time_style="medium") == "2:30:05\u202fPM", time_zone
        parts = runtime.format_time_to_parts(clock, hour_cycle="h23")
        assert parts == [
            {"type": "hour", "value": "14"},
            {"type": "literal", "value": ":"},
            {"type": "minute", "value": "30"},
        ], time_zone
        # A range of times defaults to hour and minute, like format_time.
        for options in ({}, {"hour": "2-digit", "minute": "2-digit"}):
            assert runtime.format_date_time_range(
                time(9), clock, hour_cycle="h23", **options
            ) == "09:00\u2009\u2013\u200914:30", time_zone

    en = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone="America/New_York")
    assert en.format_time(time.min, hour_cycle="h23") == "00:00"
    assert en.format_time(
        time.max, hour_cycle="h23", minute="2-digit", second="2-digit", fractional_second_digits=3
    ) == "59:59.999"
    # A time has no zone to name.
    assert en.format_time(clock, hour_cycle="h23", time_zone_name="short") == "14:30"


def test_plain_times_reject_dates_and_time_zones() -> None:
    # ZoneInfo gives a time no offset, because it needs a date to pick one.
    class NoOffset(tzinfo):
        def utcoffset(self, _value: datetime | None) -> None:
            return None

    en = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone="America/New_York")
    clock = time(14, 30)
    for callback in (
        lambda: en.format_date(clock),
        lambda: en.format_date(clock, date_style="medium"),
        lambda: en.format_date_time_range(clock, clock, date_style="medium"),
    ):
        assert_raises(ValueError, "do not overlap", callback)
    for zone in (timezone.utc, NoOffset()):
        aware = clock.replace(tzinfo=zone)
        for callback in (
            lambda: en.format_time(aware),
            lambda: en.format_time_to_parts(aware),
            lambda: en.format_date_time_range(clock, aware),
        ):
            assert_raises(ValueError, "time value must not have tzinfo", callback)


def test_aware_and_naive_datetimes_floor_microseconds() -> None:
    utc = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone="UTC")
    for naive, day, clock in (
        (datetime(1969, 12, 31, 23, 59, 59, 999999), "12/31/1969", "59:59.999"),
        (datetime(1969, 12, 31, 23, 59, 59, 1), "12/31/1969", "59:59.000"),
        (datetime(1970, 1, 1, 0, 0, 0, 999), "1/1/1970", "00:00.000"),
        (datetime(2024, 1, 2, 3, 4, 5, 123999), "1/2/2024", "04:05.123"),
        (datetime.min, "1/1/1", "00:00.000"),
        (datetime.max, "12/31/9999", "59:59.999"),
    ):
        values = [naive, naive.replace(tzinfo=timezone.utc)]
        if naive not in (datetime.min, datetime.max):
            offset = timezone(timedelta(hours=-5, minutes=-30, microseconds=-7))
            values.append(values[1].astimezone(offset))
        for value in values:
            assert utc.format_date(value) == day, value
            assert format_argument(utc, ", date", value) == day, value
            assert utc.format_time(
                value,
                hour_cycle="h23",
                minute="2-digit",
                second="2-digit",
                fractional_second_digits=3,
            ) == clock, value


def test_ranges_reject_mixed_date_kinds() -> None:
    ny = Intl(["en-US"], "en-US", {"en-US": {}}, time_zone="America/New_York")
    day = date(2024, 1, 2)
    naive = datetime(2024, 1, 5)
    aware = naive.replace(tzinfo=timezone.utc)
    clock = time(14, 30)
    for start, end in (
        (day, naive), (day, aware), (naive, aware), (day, 0), (clock, naive), (day, clock)
    ):
        assert_raises(
            ValueError,
            "same Temporal type",
            lambda: ny.format_date_time_range(start, end, date_style="medium"),
        )


def test_format_relative_time() -> None:
    en = Intl(["en-US"], "en-US", {"en-US": {}})
    fr = Intl(["fr-FR"], "en-US", {"en-US": {}, "fr-FR": {}})

    assert en.format_relative_time(-3, "day") == "3 days ago"
    assert en.format_relative_time(2, "hour", style="short") == "in 2 hr."
    assert en.format_relative_time(-1, "day", numeric="auto") == "yesterday"
    assert en.format_relative_time(5) == "in 5 seconds"
    assert fr.format_relative_time(-1, "day", numeric="auto") == "hier"

    assert_raises(TypeError, "not bool", lambda: en.format_relative_time(True, "day"))
    assert_raises(ValueError, "InvalidUnit", lambda: en.format_relative_time(1, "fortnight"))  # type: ignore[arg-type]


def test_format_plural() -> None:
    en = Intl(["en-US"], "en-US", {"en-US": {}})
    pl = Intl(["pl"], "en-US", {"en-US": {}, "pl": {}})

    assert en.format_plural(1) == "one"
    assert en.format_plural(2) == "other"
    assert en.format_plural(1, type="ordinal") == "one"
    assert en.format_plural(2, type="ordinal") == "two"
    assert en.format_plural(3, type="ordinal") == "few"
    assert en.format_plural(4, type="ordinal") == "other"
    assert pl.format_plural(1) == "one"
    assert pl.format_plural(2) == "few"
    assert pl.format_plural(5) == "many"
    assert pl.format_plural(455403, notation="compact") == "many"
    assert en.format_plural(1001, type="ordinal", notation="compact") == "other"

    assert_raises(TypeError, "not bool", lambda: en.format_plural(False))


def test_format_list_and_parts() -> None:
    en = Intl(["en-US"], "en-US", {"en-US": {}})
    fr = Intl(["fr-FR"], "en-US", {"en-US": {}, "fr-FR": {}})

    assert en.format_list(["Apple", "Banana", "Cherry"]) == "Apple, Banana, and Cherry"
    assert en.format_list(("A", "B"), type="disjunction") == "A or B"
    assert en.format_list((x for x in ["1m", "20s"]), type="unit", style="short") == "1m, 20s"
    assert fr.format_list(["A", "B", "C"]) == "A, B et C"

    parts = en.format_list_to_parts(["A", "B"])
    assert parts == [
        {"type": "element", "value": "A"},
        {"type": "literal", "value": " and "},
        {"type": "element", "value": "B"},
    ]


def test_format_display_name() -> None:
    en = Intl(["en-US"], "en-US", {"en-US": {}})
    de = Intl(["de-DE"], "en-US", {"en-US": {}, "de-DE": {}})

    assert en.format_display_name("US", type="region") == "United States"
    assert de.format_display_name("US", type="region") == "Vereinigte Staaten"
    assert en.format_display_name("USD", type="currency") == "US Dollar"
    assert en.format_display_name("fr", type="language") == "French"
    assert en.format_display_name("AA", type="region", fallback="none") is None
    assert en.format_display_name("AA", type="region", fallback="code") == "AA"

    assert_raises(ValueError, "InvalidCode", lambda: en.format_display_name("not-valid-999", type="region"))


def test_format_duration_and_parts() -> None:
    en = Intl(["en-US"], "en-US", {"en-US": {}})

    assert en.format_duration({"hours": 1, "minutes": 30, "seconds": 5}, style="long") == (
        "1 hour, 30 minutes, 5 seconds"
    )
    assert en.format_duration({"hours": 1, "minutes": 5, "seconds": 9}, style="digital") == (
        "1:05:09"
    )
    assert en.format_duration(timedelta(hours=2, minutes=15), style="short") == "2 hr, 15 min"
    assert en.format_duration(timedelta(seconds=-90), style="short") == "-1 min, 30 sec"
    assert en.format_duration(timedelta(0), style="digital") == "0:00:00"

    parts = en.format_duration_to_parts({"hours": 1, "minutes": 30}, style="short")
    assert "".join(part["value"] for part in parts) == "1 hr, 30 min"
    assert any(part.get("unit") == "hour" for part in parts)

    assert_raises(ValueError, "unknown duration field", lambda: en.format_duration({"fortnights": 1}))
    assert_raises(ValueError, "EmptyDuration", lambda: en.format_duration({}))


def test_format_methods_negotiate_regional_locales() -> None:
    for locale, expected_plural in [
        ("en-GB", "one"),
        ("fr-CA", "one"),
        ("es-MX", "one"),
        ("zh-CN", "other"),
        ("zh-TW", "other"),
        ("ar-SA", "one"),
        ("en-ZZ", "one"),
    ]:
        runtime = Intl([locale], locale, {locale: {}})
        actual = runtime.format_plural(1)
        assert actual == expected_plural, f"{locale}: got {actual!r}, expected {expected_plural!r}"
        assert runtime.format_list(["a", "b"])
        assert runtime.format_list_to_parts(["a", "b"])
        assert runtime.format_display_name("US", type="region")
        assert runtime.format_number(1234.5)
        assert runtime.format_relative_time(-1, "day")
        assert runtime.format_duration({"hours": 1})


def format_argument(runtime: Intl, argument: str, value: object) -> str:
    """Format one message argument, failing on any recovered error."""
    return runtime.format_message("value", default_message=f"{{v{argument}}}", values={"v": value})


def strict_intl(locale: str = "en-US", time_zone: str | None = None) -> Intl:
    def fail(error: IntlError) -> None:
        if error.code != IntlErrorCode.MISSING_TRANSLATION:
            raise AssertionError(str(error))

    return Intl([locale], locale, {locale: {}}, time_zone=time_zone, on_error=fail)


def test_message_instants_convert_to_the_time_zone() -> None:
    # 02:30 UTC on January 2 is still January 1 in New York.
    instant = datetime(2024, 1, 2, 2, 30, tzinfo=timezone.utc)
    epoch = int(instant.timestamp() * 1000)
    same_instant = instant.astimezone(timezone(timedelta(hours=9)))

    for time_zone, day, time in [
        ("America/New_York", "Jan 1, 2024", "9:30\u202fPM"),
        ("UTC", "Jan 2, 2024", "2:30\u202fAM"),
        ("Asia/Kolkata", "Jan 2, 2024", "8:00\u202fAM"),
        ("Asia/Tokyo", "Jan 2, 2024", "11:30\u202fAM"),
    ]:
        # Every zone formats the same message sources, so a shared cache must not keep a zone.
        runtime = strict_intl(time_zone=time_zone)
        for value in [instant, same_instant, epoch, float(epoch)]:
            assert format_argument(runtime, ", date, medium", value) == day, (time_zone, value)
            assert format_argument(runtime, ", time, short", value) == time, (time_zone, value)
            assert runtime.format_date(value, date_style="medium") == day
            assert runtime.format_time(value) == time

    # Without a time zone, both APIs use the host's.
    host = strict_intl()
    for value in [instant, epoch]:
        assert format_argument(host, ", time, short", value) == host.format_time(value)
        assert format_argument(host, ", date, ::yMMMd", value) == host.format_date(
            value, year="numeric", month="short", day="numeric"
        )


def test_message_dates_and_naive_datetimes_do_not_shift() -> None:
    class NoOffset(tzinfo):
        def utcoffset(self, _value: datetime | None) -> timedelta | None:
            return None

    for time_zone in [None, "America/Los_Angeles", "UTC", "Pacific/Kiritimati"]:
        runtime = strict_intl(time_zone=time_zone)
        assert format_argument(runtime, ", date, medium", date(2024, 1, 2)) == "Jan 2, 2024"
        # 02:30 does not exist on this day in Los Angeles or New York.
        for value in [
            datetime(2024, 3, 10, 2, 30),
            datetime(2024, 3, 10, 2, 30, tzinfo=NoOffset()),
        ]:
            assert format_argument(runtime, ", date, medium", value) == "Mar 10, 2024"
            assert format_argument(runtime, ", time, short", value) == "2:30\u202fAM"
            assert format_argument(runtime, ", time, ::HHmm", value) == "02:30"


def test_message_zone_survives_nested_formatting() -> None:
    instant = datetime(2024, 1, 2, 2, 30, tzinfo=timezone.utc)
    tokyo = strict_intl(time_zone="Asia/Tokyo")
    nested: list[str] = []

    def format_elsewhere(_error: IntlError) -> None:
        nested.append(format_argument(tokyo, ", time, short", instant))

    new_york = Intl(
        ["en-US"],
        "en",
        {"en": {}, "en-US": {}},
        time_zone="America/New_York",
        on_error=format_elsewhere,
    )
    # The missing translation runs the callback before the default message formats.
    assert format_argument(new_york, ", time, short", instant) == "9:30\u202fPM"
    assert nested == ["11:30\u202fAM"]


def test_message_number_skeletons_match_format_number() -> None:
    cases: list[tuple[str, dict[str, object]]] = [
        (", number", {}),
        (", number, ::currency/USD", {"style": "currency", "currency": "USD"}),
        (
            ", number, ::compact-short",
            {"notation": "compact", "compact_display": "short"},
        ),
        (
            ", number, ::unit/kilometer",
            {"style": "unit", "unit": "kilometer"},
        ),
        (", number, ::percent", {"style": "percent"}),
        (
            ", number, ::.00",
            {"minimum_fraction_digits": 2, "maximum_fraction_digits": 2},
        ),
    ]
    values = [0, 1, -0.0, 19.99, 1234.5, 1234567, 1e21, float("nan"), float("inf"), float("-inf")]
    for locale in ["en-US", "de-DE", "ja-JP", "ar-EG", "hi-IN"]:
        runtime = strict_intl(locale)
        for argument, options in cases:
            for value in values:
                expected = runtime.format_number(value, **options)  # type: ignore[arg-type]
                assert format_argument(runtime, argument, value) == expected, (
                    locale,
                    argument,
                    value,
                )

    en = strict_intl()
    assert format_argument(en, ", number, ::currency/USD", 19.99) == "$19.99"
    assert format_argument(en, ", number, ::compact-short", 1234567) == "1.2M"
    assert format_argument(en, ", number, ::unit/kilometer", 5) == "5 km"
    assert format_argument(en, ", number", float("nan")) == "NaN"
    assert format_argument(en, ", number", float("inf")) == "∞"
    assert format_argument(en, ", plural, one {one} other {#}", float("nan")) == "NaN"


def test_message_date_skeletons_match_standalone_formatters() -> None:
    values = [
        datetime(2024, 7, 4, 17, 5, 9, tzinfo=timezone.utc),
        datetime(2024, 7, 4, 17, 5, 9),
    ]
    for locale in ["en-US", "de-DE", "ja-JP", "ar-EG"]:
        runtime = strict_intl(locale, "America/New_York")
        for value in values:
            assert format_argument(runtime, ", date", value) == runtime.format_date(value)
            # Like FormatJS in JavaScript, a time without a style is medium, with seconds.
            assert format_argument(runtime, ", time", value) == runtime.format_time(
                value, hour="numeric", minute="numeric", second="numeric"
            )
            assert format_argument(runtime, ", date, ::MMMd", value) == runtime.format_date(
                value, month="short", day="numeric"
            )
            assert format_argument(runtime, ", time, ::HHmm", value) == runtime.format_time(
                value, hour="2-digit", minute="2-digit", hour_cycle="h23"
            )
            assert format_argument(runtime, ", time, long", value) == runtime.format_time(
                value,
                hour="numeric",
                minute="numeric",
                second="numeric",
                time_zone_name="short",
            )

    en = strict_intl(time_zone="America/New_York")
    aware, naive = values
    assert format_argument(en, ", date", aware) == "7/4/2024"
    assert format_argument(en, ", date, ::MMMd", aware) == "Jul 4"
    assert format_argument(en, ", time, ::HHmm", aware) == "13:05"
    assert format_argument(en, ", time, long", aware) == "1:05:09\u202fPM EDT"
    assert format_argument(en, ", time, long", naive) == "5:05:09\u202fPM"


def test_message_arguments_support_uncommon_locales() -> None:
    for locale in ["und", "mi", "tlh", "en-ZZ", "zh-Hant-HK"]:
        runtime = strict_intl(locale, "UTC")
        for argument, value in [
            (", number", 1234.5),
            (", date, long", 0),
            (", time, short", 0),
            (", plural, other {#}", 2),
            (", selectordinal, other {#}", 2),
        ]:
            assert format_argument(runtime, argument, value), (locale, argument)


if __name__ == "__main__":
    test_negotiates_locale()
    test_shared_catalog_preserves_fallback_and_errors()
    test_shared_catalog_is_an_immutable_snapshot()
    test_shared_catalog_supports_thread_local_formatters()
    test_intl_is_shared_across_thread_pool()
    test_intl_is_shared_across_asyncio_to_thread()
    test_shared_intl_raises_callback_errors_on_the_calling_thread()
    test_shared_catalog_validates_locales_without_compiling_messages()
    test_formats_translation_and_fallback()
    test_reports_fallback_and_formats_python_dates()
    test_formats_arguments_selects_and_plurals()
    test_falls_back_across_catalogs_and_descriptor()
    test_returns_verbatim_translation_after_all_formatting_fails()
    test_handles_missing_and_empty_messages()
    test_formats_standalone_weekdays()
    test_rejects_invalid_calls_and_values()
    test_format_number_and_parts()
    test_decimal_and_big_int_keep_every_digit()
    test_unicode_locale_keywords_reach_formatters()
    test_stub_names_exist_at_runtime()
    test_format_date_time_and_range()
    test_plain_dates_keep_their_day_in_every_zone()
    test_plain_dates_have_no_time_fields()
    test_naive_datetimes_are_wall_clock_and_aware_are_instants()
    test_plain_times_keep_their_clock_in_every_zone()
    test_plain_times_reject_dates_and_time_zones()
    test_aware_and_naive_datetimes_floor_microseconds()
    test_ranges_reject_mixed_date_kinds()
    test_format_relative_time()
    test_format_plural()
    test_format_list_and_parts()
    test_format_display_name()
    test_format_duration_and_parts()
    test_format_methods_negotiate_regional_locales()
    test_message_instants_convert_to_the_time_zone()
    test_message_dates_and_naive_datetimes_do_not_shift()
    test_message_zone_survives_nested_formatting()
    test_message_number_skeletons_match_format_number()
    test_message_date_skeletons_match_standalone_formatters()
    test_message_arguments_support_uncommon_locales()
