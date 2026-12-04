use pyo3::{
    exceptions::{PyRuntimeError, PyValueError},
    prelude::*,
};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FractionEntry {
    digits: u8,
    cash_digits: Option<u8>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RegionCurrencyEntry {
    currency: String,
    from: Option<String>,
    to: Option<String>,
    #[serde(default = "default_true")]
    tender: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurrencyData {
    minor_units: BTreeMap<String, u8>,
    default_digits: u8,
    fractions: BTreeMap<String, FractionEntry>,
    regions: BTreeMap<String, Vec<RegionCurrencyEntry>>,
}

fn load() -> PyResult<&'static CurrencyData> {
    static DATA: OnceLock<Result<CurrencyData, String>> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!(env!("FORMATJS_CURRENCY_DATA")))
            .map_err(|error| error.to_string())
    })
    .as_ref()
    .map_err(|error| PyRuntimeError::new_err(error.clone()))
}

fn normalize_currency_code(currency: &str) -> PyResult<String> {
    if currency.len() != 3 || !currency.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return Err(PyValueError::new_err(format!(
            "Invalid currency code: {currency}"
        )));
    }
    Ok(currency.to_ascii_uppercase())
}

#[pyfunction]
pub(crate) fn currency_minor_units(currency: &str) -> PyResult<u8> {
    let code = currency.to_ascii_uppercase();
    load()?
        .minor_units
        .get(&code)
        .copied()
        .ok_or_else(|| PyValueError::new_err(format!("Unknown currency code: {currency}")))
}

#[pyfunction]
pub(crate) fn currency_minor_scale(currency: &str) -> PyResult<u64> {
    let units = currency_minor_units(currency)?;
    Ok(10_u64.pow(u32::from(units)))
}

#[pyfunction]
#[pyo3(signature = (currency, cash = false))]
pub(crate) fn currency_digits(currency: &str, cash: bool) -> PyResult<u8> {
    let code = normalize_currency_code(currency)?;
    let data = load()?;
    Ok(match data.fractions.get(&code) {
        Some(entry) if cash => entry.cash_digits.unwrap_or(entry.digits),
        Some(entry) => entry.digits,
        None => data.default_digits,
    })
}

#[pyfunction]
#[pyo3(signature = (territory, start_date = None, end_date = None, tender = true, non_tender = false))]
pub(crate) fn territory_currencies(
    territory: &str,
    start_date: Option<&str>,
    end_date: Option<&str>,
    tender: bool,
    non_tender: bool,
) -> PyResult<Vec<String>> {
    let code = territory.to_ascii_uppercase();
    let Some(entries) = load()?.regions.get(&code) else {
        return Ok(Vec::new());
    };

    let mut result = Vec::new();
    for entry in entries {
        let tender_match = (entry.tender && tender) || (!entry.tender && non_tender);
        if !tender_match {
            continue;
        }
        if let (Some(start), Some(to)) = (start_date, entry.to.as_deref())
            && to < start
        {
            continue;
        }
        if let (Some(end), Some(from)) = (end_date, entry.from.as_deref())
            && from > end
        {
            continue;
        }
        if !result.iter().any(|existing| existing == &entry.currency) {
            result.push(entry.currency.clone());
        }
    }
    Ok(result)
}

#[pyfunction]
pub(crate) fn default_currency(territory: &str, today: &str) -> PyResult<Option<String>> {
    let currencies = territory_currencies(territory, Some(today), Some(today), true, false)?;
    Ok(currencies.into_iter().next())
}
