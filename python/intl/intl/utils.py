"""CLDR and ISO 4217 currency and territory utilities."""

from datetime import date, datetime

from intl._native import currency_digits as _currency_digits
from intl._native import currency_minor_scale as _currency_minor_scale
from intl._native import currency_minor_units as _currency_minor_units
from intl._native import default_currency as _default_currency
from intl._native import territory_currencies as _territory_currencies


def _to_iso_date(value: date | datetime | None) -> str | None:
    if value is None:
        return None
    if isinstance(value, datetime):
        return value.date().isoformat()
    return value.isoformat()


def currency_minor_units(currency: str) -> int:
    """Return ISO 4217 minor unit exponent for a currency code.

    Uses the official ISO 4217 minor-unit table (for example, 2 for USD,
    0 for JPY, 3 for KWD, 2 for IDR/HUF/COP). Use this for payment,
    settlement, and minor-unit storage scaling rather than UI display.
    Raises ValueError for unknown or non-numeric currency codes.
    """
    return _currency_minor_units(currency)


def currency_minor_scale(currency: str) -> int:
    """Return ISO 4217 minor unit scale (10 ** currency_minor_units(currency))."""
    return _currency_minor_scale(currency)


def currency_digits(currency: str, *, cash: bool = False) -> int:
    """Return CLDR fraction digits for display or cash rounding.

    Uses CLDR supplemental currencyData fractions (for example, 2 for USD,
    0 for JPY, 3 for KWD, 0 for IDR/HUF/COP). Falls back to the CLDR default
    (2) for unlisted 3-letter ISO currency codes. Raises ValueError for
    malformed currency codes.
    """
    return _currency_digits(currency, cash)


def territory_currencies(
    territory: str,
    *,
    start_date: date | datetime | None = None,
    end_date: date | datetime | None = None,
    tender: bool = True,
    non_tender: bool = False,
) -> list[str]:
    """Return ISO 4217 currency codes for a territory from CLDR currencyData.

    When both start_date and end_date are None, filters for currencies active
    today. When one bound is provided, filters for currencies active on or
    after start_date (or on or before end_date). Unknown territories return [].
    """
    if start_date is None and end_date is None:
        today = date.today().isoformat()
        start = today
        end = today
    else:
        start = _to_iso_date(start_date)
        end = _to_iso_date(end_date)
    return _territory_currencies(territory, start, end, tender, non_tender)


def default_currency(territory: str) -> str | None:
    """Return the active legal-tender default currency for a territory, or None."""
    return _default_currency(territory, date.today().isoformat())


__all__ = [
    "currency_digits",
    "currency_minor_scale",
    "currency_minor_units",
    "default_currency",
    "territory_currencies",
]
