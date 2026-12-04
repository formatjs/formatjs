"""Tests for intl.utils CLDR and ISO 4217 helpers."""

from datetime import date, datetime, timezone
import unittest

from intl.utils import (
    currency_digits,
    currency_minor_scale,
    currency_minor_units,
    default_currency,
    territory_currencies,
)


class UtilsTest(unittest.TestCase):
    def test_currency_minor_units_iso4217(self) -> None:
        self.assertEqual(currency_minor_units("USD"), 2)
        self.assertEqual(currency_minor_units("usd"), 2)
        self.assertEqual(currency_minor_units("EUR"), 2)
        self.assertEqual(currency_minor_units("JPY"), 0)
        self.assertEqual(currency_minor_units("KRW"), 0)
        self.assertEqual(currency_minor_units("KWD"), 3)
        self.assertEqual(currency_minor_units("BHD"), 3)
        self.assertEqual(currency_minor_units("CLF"), 4)
        # ISO 4217 minor units stay 2 even where CLDR display digits are 0.
        self.assertEqual(currency_minor_units("IDR"), 2)
        self.assertEqual(currency_minor_units("HUF"), 2)
        self.assertEqual(currency_minor_units("COP"), 2)

        for invalid in ("", "US", "USDD", "UNKNOWN", "XXX", "XAU"):
            with self.assertRaises(ValueError):
                currency_minor_units(invalid)

    def test_currency_minor_scale(self) -> None:
        self.assertEqual(currency_minor_scale("USD"), 100)
        self.assertEqual(currency_minor_scale("JPY"), 1)
        self.assertEqual(currency_minor_scale("KWD"), 1000)
        self.assertEqual(currency_minor_scale("CLF"), 10000)
        self.assertEqual(currency_minor_scale("IDR"), 100)
        with self.assertRaises(ValueError):
            currency_minor_scale("UNKNOWN")

    def test_currency_digits_cldr(self) -> None:
        self.assertEqual(currency_digits("USD"), 2)
        self.assertEqual(currency_digits("usd"), 2)
        self.assertEqual(currency_digits("JPY"), 0)
        self.assertEqual(currency_digits("KRW"), 0)
        self.assertEqual(currency_digits("KWD"), 3)
        # CLDR display digits for IDR/HUF/COP are 0.
        self.assertEqual(currency_digits("IDR"), 0)
        self.assertEqual(currency_digits("HUF"), 0)
        self.assertEqual(currency_digits("COP"), 0)
        # Cash digits fall back to display digits when unspecified and use
        # CLDR _cashDigits when specified.
        self.assertEqual(currency_digits("USD", cash=True), 2)
        self.assertEqual(currency_digits("TWD"), 2)
        self.assertEqual(currency_digits("TWD", cash=True), 0)
        # Unlisted valid 3-letter codes fall back to CLDR DEFAULT (2).
        self.assertEqual(currency_digits("ZZZ"), 2)

        for invalid in ("", "US", "USDD", "123"):
            with self.assertRaises(ValueError):
                currency_digits(invalid)

    def test_territory_currencies(self) -> None:
        self.assertEqual(territory_currencies("US"), ["USD"])
        self.assertEqual(territory_currencies("us"), ["USD"])
        self.assertEqual(territory_currencies("JP"), ["JPY"])
        self.assertEqual(territory_currencies("DE"), ["EUR"])
        self.assertEqual(territory_currencies("VN"), ["VND"])
        self.assertEqual(territory_currencies("GB"), ["GBP"])
        self.assertEqual(territory_currencies("ZZ"), [])

        # Historical date filtering
        self.assertEqual(
            territory_currencies(
                "DE",
                start_date=date(1995, 1, 1),
                end_date=date(1995, 12, 31),
            ),
            ["DEM"],
        )
        self.assertEqual(
            territory_currencies(
                "DE",
                start_date=date(2000, 1, 1),
                end_date=date(2000, 12, 31),
            ),
            ["EUR", "DEM"],
        )
        self.assertEqual(
            territory_currencies(
                "DE",
                start_date=datetime(2025, 1, 1, tzinfo=timezone.utc),
                end_date=datetime(2025, 1, 1, tzinfo=timezone.utc),
            ),
            ["EUR"],
        )
        # Open-ended bounds
        self.assertIn(
            "DEM",
            territory_currencies("DE", end_date=date(1990, 1, 1)),
        )
        self.assertEqual(
            territory_currencies("DE", start_date=date(2020, 1, 1)),
            ["EUR"],
        )
        # Non-tender filtering
        self.assertEqual(
            territory_currencies("US", tender=False, non_tender=True),
            ["USN"],
        )
        self.assertEqual(
            territory_currencies("US", tender=True, non_tender=True),
            ["USD", "USN"],
        )
        self.assertEqual(
            territory_currencies(
                "US",
                start_date=date(2010, 1, 1),
                end_date=date(2010, 12, 31),
                tender=False,
                non_tender=True,
            ),
            ["USN", "USS"],
        )

    def test_default_currency(self) -> None:
        self.assertEqual(default_currency("US"), "USD")
        self.assertEqual(default_currency("us"), "USD")
        self.assertEqual(default_currency("JP"), "JPY")
        self.assertEqual(default_currency("DE"), "EUR")
        self.assertEqual(default_currency("VN"), "VND")
        self.assertEqual(default_currency("GB"), "GBP")
        self.assertEqual(default_currency("NA"), "NAD")
        self.assertEqual(default_currency("BT"), "BTN")
        self.assertIsNone(default_currency("ZZ"))


if __name__ == "__main__":
    unittest.main()
