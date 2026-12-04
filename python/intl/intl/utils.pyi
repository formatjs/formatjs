from datetime import date, datetime

def currency_minor_units(currency: str) -> int: ...
def currency_minor_scale(currency: str) -> int: ...
def currency_digits(currency: str, *, cash: bool = False) -> int: ...
def territory_currencies(
    territory: str,
    *,
    start_date: date | datetime | None = None,
    end_date: date | datetime | None = None,
    tender: bool = True,
    non_tender: bool = False,
) -> list[str]: ...
def default_currency(territory: str) -> str | None: ...

__all__ = [
    "currency_digits",
    "currency_minor_scale",
    "currency_minor_units",
    "default_currency",
    "territory_currencies",
]
