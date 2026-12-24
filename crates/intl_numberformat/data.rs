use crate::Error;
use formatjs_intl_data::{CompactMap, CompactStrMap};
#[cfg(feature = "compiled_data")]
use formatjs_intl_data::{Compiled, KeyAction, Pool, Value};
use formatjs_intl_locale::matcher::canonicalize_data_locale;
use formatjs_intl_pluralrules::LocaleRules;
use serde::Deserialize;
use std::collections::BTreeMap;
#[cfg(feature = "compiled_data")]
use std::collections::BTreeSet;
#[cfg(feature = "compiled_data")]
use std::sync::OnceLock;
use std::sync::{Arc, RwLock};

pub(crate) type Plurals = CompactStrMap;
pub(crate) type Compact = CompactMap<Plurals>;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pack {
    format_version: u8,
    locale: String,
    #[serde(default)]
    aliases: Vec<String>,
    data: RawData,
    plurals: LocaleRules,
}

#[derive(Deserialize)]
struct RawData {
    nu: Vec<String>,
    #[serde(default)]
    currencies: BTreeMap<String, Currency>,
    numbers: Numbers,
    #[serde(default)]
    units: Units,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Currency {
    pub display_name: Plurals,
    pub symbol: String,
    pub narrow: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Numbers {
    #[serde(default)]
    pub pattern_plans: Option<NumberPatterns>,
    #[serde(default)]
    pub aliases: CompactStrMap,
    #[serde(default = "one")]
    pub minimum_grouping_digits: usize,
    pub nu: Vec<String>,
    pub symbols: CompactMap<Symbols>,
    pub decimal: CompactMap<DecimalPatterns>,
    #[serde(default)]
    pub currency: CompactMap<CurrencyPatterns>,
    #[serde(default)]
    pub percent: CompactStrMap,
}
fn one() -> usize {
    1
}

#[derive(Deserialize)]
pub(crate) struct NumberPatterns {
    pub version: u8,
    pub standard: BTreeMap<String, Vec<usize>>,
    pub compact: BTreeMap<String, Vec<usize>>,
    pub plans: Vec<PatternPlan>,
    pub tokens: Vec<(String, String)>,
}

pub(crate) type PatternPlan = Vec<usize>;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Symbols {
    pub decimal: String,
    pub group: String,
    pub percent_sign: String,
    pub plus_sign: String,
    pub minus_sign: String,
    pub exponential: String,
    pub infinity: String,
    pub nan: String,
    #[serde(default)]
    pub approximately_sign: String,
    pub range_sign: String,
    pub currency_group: Option<String>,
    pub currency_decimal: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct DecimalPatterns {
    pub standard: String,
    #[serde(default)]
    pub long: Compact,
    #[serde(default)]
    pub short: Compact,
}

/// A single currency-name pattern, or patterns by plural category.
#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum UnitPattern {
    Single(String),
    Plural(Plurals),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurrencyPatterns {
    pub standard: String,
    pub accounting: String,
    pub unit_pattern: UnitPattern,
    pub currency_spacing: CurrencySpacing,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CurrencySpacing {
    pub before_insert_between: String,
    pub after_insert_between: String,
}

#[derive(Default, Deserialize)]
pub(crate) struct Units {
    #[serde(default)]
    pub simple: BTreeMap<String, Unit>,
    #[serde(default)]
    pub compound: BTreeMap<String, CompactStrMap>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Unit {
    pub long: Plurals,
    pub short: Plurals,
    pub narrow: Plurals,
    #[serde(default)]
    pub per_unit: CompactStrMap,
}

pub(crate) struct PreparedPattern {
    pub plan: PatternPlan,
    pub tokens: Vec<(String, String)>,
}

type PatternCache = RwLock<BTreeMap<(String, i8, bool, bool), Arc<PreparedPattern>>>;

pub struct LocaleData {
    pub(crate) legacy_patterns: PatternCache,
    pub(crate) locale: String,
    pub(crate) aliases: Vec<String>,
    pub(crate) nu: Vec<String>,
    pub(crate) currencies: RwLock<BTreeMap<String, Option<Arc<Currency>>>>,
    pub(crate) numbers: Numbers,
    pub(crate) units: RwLock<Units>,
    pub(crate) plurals: LocaleRules,
    #[cfg(feature = "compiled_data")]
    compiled: Option<&'static Compiled<LocaleData>>,
    #[cfg(feature = "compiled_data")]
    compact_decimals: RwLock<Vec<(String, bool, Arc<Compact>)>>,
    #[cfg(feature = "compiled_data")]
    loaded_simple_units: RwLock<BTreeSet<String>>,
    #[cfg(feature = "compiled_data")]
    loaded_compound_units: OnceLock<()>,
}

#[cfg(feature = "compiled_data")]
#[derive(Deserialize)]
struct CurrencySubsetPack {
    #[serde(default)]
    data: CurrencySubsetData,
}

#[cfg(feature = "compiled_data")]
#[derive(Default, Deserialize)]
struct CurrencySubsetData {
    #[serde(default)]
    currencies: BTreeMap<String, Currency>,
}

#[cfg(feature = "compiled_data")]
#[derive(Deserialize)]
struct UnitsSubsetPack {
    #[serde(default)]
    data: UnitsSubsetData,
}

#[cfg(feature = "compiled_data")]
#[derive(Default, Deserialize)]
struct UnitsSubsetData {
    #[serde(default)]
    units: Units,
}

impl Numbers {
    pub fn system<'a>(&'a self, requested: &'a str) -> Result<&'a str, Error> {
        let mut selected = requested;
        for _ in 0..=self.aliases.len() {
            match self.aliases.get(selected) {
                Some(alias) => selected = alias,
                None => return Ok(selected),
            }
        }
        Err(Error::InvalidData("Cyclic numbering-system aliases".into()))
    }
}

impl LocaleData {
    pub fn from_json(json: &str) -> Result<Self, Error> {
        let pack: Pack =
            serde_json::from_str(json).map_err(|error| Error::InvalidData(error.to_string()))?;
        Self::from_pack_inner(pack, true)
    }

    #[cfg(feature = "compiled_data")]
    pub(crate) fn from_compiled(compiled: &'static Compiled<LocaleData>) -> Result<Self, Error> {
        let mut filter = |path: &[&str]| match path {
            ["data"]
            | ["data", "numbers"]
            | ["data", "numbers", "decimal"]
            | ["data", "numbers", "decimal", _] => KeyAction::Descend,
            ["data", "currencies"]
            | ["data", "units"]
            | ["data", "numbers", "decimal", _, "long"]
            | ["data", "numbers", "decimal", _, "short"] => KeyAction::Skip,
            _ => KeyAction::DecodeAll,
        };
        let mut value = compiled
            .resolve_filtered(&mut filter)
            .map_err(Error::InvalidData)?;
        formatjs_intl_data::expand_pool_value_filtered(
            &mut value,
            compiled.pool(),
            &[],
            &mut filter,
        )
        .map_err(Error::InvalidData)?;
        let pack: Pack = value
            .deserialized()
            .map_err(|error| Error::InvalidData(error.to_string()))?;
        let mut data = Self::from_pack_inner(pack, true)?;
        data.compiled = Some(compiled);
        Ok(data)
    }

    #[cfg(feature = "compiled_data")]
    pub fn from_compiled_decimal_only(
        value: Value,
        pool: Option<&'static Pool>,
    ) -> Result<Self, Error> {
        let pack: Pack =
            formatjs_intl_data::expand_and_deserialize(value, pool).map_err(Error::InvalidData)?;
        Self::from_pack_inner(pack, false)
    }

    fn from_pack_inner(pack: Pack, validate_all_styles: bool) -> Result<Self, Error> {
        if pack.format_version != 1 || pack.data.nu.is_empty() || pack.data.numbers.nu.is_empty() {
            return Err(Error::InvalidData(
                "Invalid NumberFormat locale pack".into(),
            ));
        }
        let locale = canonicalize_data_locale(&pack.locale).map_err(|_| Error::InvalidLocale)?;
        let aliases = pack
            .aliases
            .iter()
            .map(|tag| canonicalize_data_locale(tag))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| Error::InvalidLocale)?;
        for system in pack.data.nu.iter().chain(&pack.data.numbers.nu) {
            let system = pack.data.numbers.system(system)?;
            if !pack.data.numbers.symbols.contains_key(system)
                || !pack.data.numbers.decimal.contains_key(system)
                || (validate_all_styles
                    && (!pack.data.numbers.currency.contains_key(system)
                        || !pack.data.numbers.percent.contains_key(system)))
            {
                return Err(Error::InvalidData(format!(
                    "Incomplete numbering system: {system}"
                )));
            }
        }
        if let Some(patterns) = &pack.data.numbers.pattern_plans {
            if patterns.version != 1
                || patterns
                    .standard
                    .values()
                    .chain(patterns.compact.values())
                    .any(|ids| ids.len() != 6 || ids.iter().any(|id| *id >= patterns.plans.len()))
                || patterns.plans.iter().any(|plan| {
                    plan.len() < 2
                        || plan[..2].contains(&0)
                        || plan[2..].iter().any(|id| *id >= patterns.tokens.len())
                })
                || patterns.tokens.iter().any(|(kind, _)| {
                    !matches!(
                        kind.as_str(),
                        "number"
                            | "literal"
                            | "compact"
                            | "currency"
                            | "minusSign"
                            | "plusSign"
                            | "percentSign"
                            | "approximatelySign"
                    )
                })
            {
                return Err(Error::InvalidData(
                    "Invalid compiled number patterns".into(),
                ));
            }
        }
        let currencies = pack
            .data
            .currencies
            .into_iter()
            .map(|(k, v)| (k, Some(Arc::new(v))))
            .collect();
        let plurals = pack.plurals;
        Ok(Self {
            legacy_patterns: RwLock::default(),
            locale,
            aliases,
            nu: pack.data.nu,
            currencies: RwLock::new(currencies),
            numbers: pack.data.numbers,
            units: RwLock::new(pack.data.units),
            plurals,
            #[cfg(feature = "compiled_data")]
            compiled: None,
            #[cfg(feature = "compiled_data")]
            compact_decimals: RwLock::default(),
            #[cfg(feature = "compiled_data")]
            loaded_simple_units: RwLock::default(),
            #[cfg(feature = "compiled_data")]
            loaded_compound_units: OnceLock::new(),
        })
    }

    pub(crate) fn compact_decimal(&self, system: &str, long: bool) -> Option<Arc<Compact>> {
        #[cfg(feature = "compiled_data")]
        if let Some(compiled) = self.compiled {
            if let Ok(cache) = self.compact_decimals.read() {
                if let Some((_, _, entry)) = cache
                    .iter()
                    .find(|(s, is_long, _)| *is_long == long && s == system)
                {
                    return Some(Arc::clone(entry));
                }
            }
            let style_key = if long { "long" } else { "short" };
            let mut filter = |path: &[&str]| match path {
                ["data"] | ["data", "numbers"] | ["data", "numbers", "decimal"] => {
                    KeyAction::Descend
                }
                ["data", "numbers", "decimal", nu] if *nu == system => KeyAction::Descend,
                ["data", "numbers", "decimal", nu, style]
                    if *nu == system && *style == style_key =>
                {
                    KeyAction::DecodeAll
                }
                _ => KeyAction::Skip,
            };
            let loaded = compiled
                .resolve_filtered(&mut filter)
                .and_then(|mut value| {
                    formatjs_intl_data::expand_pool_value_filtered(
                        &mut value,
                        compiled.pool(),
                        &[],
                        &mut filter,
                    )?;
                    let mut cur = &value;
                    for key in ["data", "numbers", "decimal", system, style_key] {
                        let Value::Map(entries) = cur else {
                            return Ok(Arc::new(Compact::new()));
                        };
                        let Some((_, next)) = entries
                            .iter()
                            .find(|(k, _)| matches!(k, Value::Text(name) if name == key))
                        else {
                            return Ok(Arc::new(Compact::new()));
                        };
                        cur = next;
                    }
                    let compact: Compact = cur.deserialized().map_err(|error| error.to_string())?;
                    Ok(Arc::new(compact))
                })
                .unwrap_or_else(|_| Arc::new(Compact::new()));
            if let Ok(mut cache) = self.compact_decimals.write() {
                if !cache
                    .iter()
                    .any(|(s, is_long, _)| *is_long == long && s == system)
                {
                    cache.push((system.to_owned(), long, Arc::clone(&loaded)));
                }
            }
            return Some(loaded);
        }
        #[cfg(not(feature = "compiled_data"))]
        let _ = (system, long);
        None
    }

    pub(crate) fn currency(&self, code: &str) -> Option<Arc<Currency>> {
        if let Ok(map) = self.currencies.read() {
            if let Some(entry) = map.get(code) {
                return entry.clone();
            }
        }
        #[cfg(feature = "compiled_data")]
        if let Some(compiled) = self.compiled {
            let mut filter = |path: &[&str]| match path {
                ["data"] | ["data", "currencies"] => KeyAction::Descend,
                ["data", "currencies", key] if *key == code => KeyAction::DecodeAll,
                _ => KeyAction::Skip,
            };
            let loaded = compiled
                .resolve_filtered(&mut filter)
                .and_then(|mut value| {
                    formatjs_intl_data::expand_pool_value_filtered(
                        &mut value,
                        compiled.pool(),
                        &[],
                        &mut filter,
                    )?;
                    let mut parsed: CurrencySubsetPack =
                        value.deserialized().map_err(|error| error.to_string())?;
                    Ok(parsed.data.currencies.remove(code).map(Arc::new))
                })
                .ok()
                .flatten();
            if let Ok(mut map) = self.currencies.write() {
                map.insert(code.to_owned(), loaded.clone());
            }
            return loaded;
        }
        None
    }

    pub(crate) fn ensure_unit(&self, unit: &str) {
        #[cfg(feature = "compiled_data")]
        if let Some(compiled) = self.compiled {
            let mut needed: Vec<&str> = Vec::with_capacity(4);
            needed.push(unit);
            needed.push("fallback");
            let mut need_compound = false;
            if let Some((num, den)) = unit.split_once("-per-") {
                needed.push(num);
                needed.push(den);
                need_compound = self.loaded_compound_units.get().is_none();
            }
            let missing: Vec<&str> = match self.loaded_simple_units.read() {
                Ok(loaded) => needed
                    .into_iter()
                    .filter(|name| !loaded.contains(*name))
                    .collect(),
                Err(_) => return,
            };
            if missing.is_empty() && !need_compound {
                return;
            }
            let mut filter = |path: &[&str]| match path {
                ["data"] | ["data", "units"] => KeyAction::Descend,
                ["data", "units", "simple"] if !missing.is_empty() => KeyAction::Descend,
                ["data", "units", "simple", key] if missing.contains(key) => KeyAction::DecodeAll,
                ["data", "units", "compound"] if need_compound => KeyAction::DecodeAll,
                _ => KeyAction::Skip,
            };
            let Ok(mut value) = compiled.resolve_filtered(&mut filter) else {
                return;
            };
            if formatjs_intl_data::expand_pool_value_filtered(
                &mut value,
                compiled.pool(),
                &[],
                &mut filter,
            )
            .is_err()
            {
                return;
            }
            let Ok(parsed) = value.deserialized::<UnitsSubsetPack>() else {
                return;
            };
            if let Ok(mut units) = self.units.write() {
                for (k, v) in parsed.data.units.simple {
                    units.simple.entry(k).or_insert(v);
                }
                if need_compound {
                    for (k, v) in parsed.data.units.compound {
                        units.compound.entry(k).or_insert(v);
                    }
                    let _ = self.loaded_compound_units.set(());
                }
            }
            if let Ok(mut loaded) = self.loaded_simple_units.write() {
                for name in missing {
                    loaded.insert(name.to_owned());
                }
            }
        }
        #[cfg(not(feature = "compiled_data"))]
        let _ = unit;
    }

    pub fn locale(&self) -> &str {
        &self.locale
    }
    pub fn numbering_systems(&self) -> &[String] {
        &self.nu
    }

    pub fn add_unit_data(&self, json: &str) -> Result<(), Error> {
        let additional: Units =
            serde_json::from_str(json).map_err(|error| Error::InvalidData(error.to_string()))?;
        let mut units = self
            .units
            .write()
            .map_err(|_| Error::InvalidData("Unit data lock poisoned".into()))?;
        // __addUnitData extends existing instances as well as future ones.
        // https://github.com/formatjs/formatjs/blob/9e91be2686383ab389c90d1e6294de446aa0e6d0/packages/intl-numberformat/core.ts
        units.simple.extend(additional.simple);
        units.compound.extend(additional.compound);
        Ok(())
    }
}

impl<'de> serde::Deserialize<'de> for LocaleData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let pack = Pack::deserialize(deserializer)?;
        Self::from_pack_inner(pack, true).map_err(serde::de::Error::custom)
    }
}
