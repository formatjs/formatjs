use crate::{Configuration, Display, Duration, Style, Unit, UnitStyle};
use formatjs_intl_listformat as list;
use formatjs_intl_numberformat as number;
use serde::Serialize;
use std::collections::HashMap;
#[cfg(feature = "compiled_data")]
use std::sync::OnceLock;

#[derive(Debug)]
pub enum RenderError {
    Number(number::Error),
    List(list::Error),
    InvalidParts,
}
impl From<number::Error> for RenderError {
    fn from(error: number::Error) -> Self {
        Self::Number(error)
    }
}
impl From<list::Error> for RenderError {
    fn from(error: list::Error) -> Self {
        Self::List(error)
    }
}
impl std::fmt::Display for RenderError {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(output, "{self:?}")
    }
}
impl std::error::Error for RenderError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Part {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<&'static str>,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Width {
    Long,
    Short,
    Narrow,
}
impl Width {
    fn name(self) -> &'static str {
        match self {
            Self::Long => "long",
            Self::Short => "short",
            Self::Narrow => "narrow",
        }
    }
    fn list_style(self) -> list::Style {
        match self {
            Self::Long => list::Style::Long,
            Self::Short => list::Style::Short,
            Self::Narrow => list::Style::Narrow,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Presentation {
    Decimal(bool),
    Unit(Unit, Width),
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Fraction {
    Default,
    Flexible,
    Fixed(u8),
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct NumberSpec {
    presentation: Presentation,
    fraction: Fraction,
    sign_never: bool,
}
impl NumberSpec {
    fn options(self, numbering_system: &str) -> number::Options {
        let mut options = number::Options {
            numbering_system: Some(numbering_system.to_owned()),
            sign_display: self.sign_never.then(|| "never".into()),
            ..Default::default()
        };
        match self.presentation {
            Presentation::Decimal(two_digit) => {
                options.use_grouping = Some(number::GroupingInput::Boolean(false));
                options.digits.minimum_integer_digits = two_digit.then_some(2.0);
            }
            Presentation::Unit(unit, width) => {
                options.style = Some("unit".into());
                options.unit = Some(unit.singular().into());
                options.unit_display = Some(width.name().into());
            }
        }
        // ECMA-402 §§13.5.11 steps 11–14 and 13.5.15 step 4.h.ii set precision.
        // https://tc39.es/ecma402/#sec-formatnumericseconds
        // https://tc39.es/ecma402/#sec-partitiondurationformatpattern
        match self.fraction {
            Fraction::Default => {}
            Fraction::Flexible => {
                options.digits.minimum_fraction_digits = Some(0.0);
                options.digits.maximum_fraction_digits = Some(9.0);
                options.digits.rounding_mode = Some("trunc".into());
            }
            Fraction::Fixed(digits) => {
                options.digits.minimum_fraction_digits = Some(f64::from(digits));
                options.digits.maximum_fraction_digits = Some(f64::from(digits));
                options.digits.rounding_mode = Some("trunc".into());
            }
        }
        options
    }
}

type NumberCache = HashMap<String, HashMap<String, HashMap<NumberSpec, number::NumberFormat>>>;

fn format_decimal_buf(
    buf: &mut [u8; 64],
    value: i128,
    scale_digits: usize,
    scale: i128,
    negative_zero: bool,
) -> &str {
    if negative_zero {
        return "-0";
    }
    let mut pos = buf.len();
    let negative = value < 0;
    let magnitude = value.unsigned_abs();
    if scale_digits == 0 {
        let mut n = magnitude;
        loop {
            pos -= 1;
            buf[pos] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
    } else {
        let scale_u = scale as u128;
        let mut frac = magnitude % scale_u;
        for _ in 0..scale_digits {
            pos -= 1;
            buf[pos] = b'0' + (frac % 10) as u8;
            frac /= 10;
        }
        pos -= 1;
        buf[pos] = b'.';
        let mut int = magnitude / scale_u;
        loop {
            pos -= 1;
            buf[pos] = b'0' + (int % 10) as u8;
            int /= 10;
            if int == 0 {
                break;
            }
        }
    }
    if negative {
        pos -= 1;
        buf[pos] = b'-';
    }
    // SAFETY: only ASCII digits, '.', and '-' were written into buf[pos..].
    unsafe { std::str::from_utf8_unchecked(&buf[pos..]) }
}

/// One dependency context per installation. Locale packs are caller selected;
/// memoized formatters retain their data when later packs replace registry entries.
#[derive(Default)]
pub struct Renderer {
    #[cfg(feature = "compiled_data")]
    use_compiled_data: bool,
    #[cfg(feature = "compiled_data")]
    custom_number_data: bool,
    numbers: Option<number::registry::Registry>,
    supported_systems: Vec<String>,
    lists: Option<list::registry::Registry>,
    number_cache: NumberCache,
    list_cache: HashMap<String, [Option<list::ListFormat>; 3]>,
}
impl Renderer {
    pub(crate) fn initial() -> Self {
        #[cfg(feature = "compiled_data")]
        {
            Self {
                use_compiled_data: true,
                ..Self::default()
            }
        }
        #[cfg(not(feature = "compiled_data"))]
        {
            Self::default()
        }
    }

    #[cfg(feature = "compiled_data")]
    pub fn with_compiled_data() -> Self {
        Self::initial()
    }

    fn init_numbers(
        slot: &mut Option<number::registry::Registry>,
        #[cfg(feature = "compiled_data")] use_compiled_data: bool,
    ) -> &mut number::registry::Registry {
        slot.get_or_insert_with(|| {
            #[cfg(feature = "compiled_data")]
            if use_compiled_data {
                return number::registry::Registry::with_compiled_data();
            }
            number::registry::Registry::default()
        })
    }

    fn init_lists(
        slot: &mut Option<list::registry::Registry>,
        #[cfg(feature = "compiled_data")] use_compiled_data: bool,
    ) -> &mut list::registry::Registry {
        slot.get_or_insert_with(|| {
            #[cfg(feature = "compiled_data")]
            if use_compiled_data {
                return list::registry::Registry::with_compiled_data();
            }
            list::registry::Registry::default()
        })
    }

    fn compute_supported_numbering_systems(
        numbers: &number::registry::Registry,
        candidates: &[String],
    ) -> Vec<String> {
        candidates
            .iter()
            .filter(|system| {
                numbers
                    .create(
                        &["en".into()],
                        &number::Options {
                            numbering_system: Some((*system).clone()),
                            ..Default::default()
                        },
                    )
                    .is_ok_and(|formatter| {
                        formatter.resolved_options().numbering_system == **system
                    })
            })
            .cloned()
            .collect()
    }

    pub(crate) fn supported_numbering_systems(&mut self, candidates: &[String]) -> &[String] {
        #[cfg(feature = "compiled_data")]
        if self.use_compiled_data && !self.custom_number_data {
            static COMPILED_SUPPORTED_SYSTEMS: OnceLock<Vec<String>> = OnceLock::new();
            return COMPILED_SUPPORTED_SYSTEMS
                .get_or_init(|| {
                    let numbers = Self::init_numbers(&mut self.numbers, self.use_compiled_data);
                    Self::compute_supported_numbering_systems(numbers, candidates)
                })
                .as_slice();
        }
        if self.supported_systems.is_empty() {
            let numbers = Self::init_numbers(
                &mut self.numbers,
                #[cfg(feature = "compiled_data")]
                self.use_compiled_data,
            );
            self.supported_systems = Self::compute_supported_numbering_systems(numbers, candidates);
        }
        &self.supported_systems
    }

    pub fn add_number_data(&mut self, json: &str) -> Result<(), RenderError> {
        #[cfg(feature = "compiled_data")]
        {
            self.custom_number_data = true;
        }
        self.supported_systems.clear();
        let numbers = Self::init_numbers(
            &mut self.numbers,
            #[cfg(feature = "compiled_data")]
            self.use_compiled_data,
        );
        Ok(numbers.add_locale_data(json)?)
    }
    pub fn add_number_unit_data(&mut self, locale: &str, json: &str) -> Result<(), RenderError> {
        let numbers = Self::init_numbers(
            &mut self.numbers,
            #[cfg(feature = "compiled_data")]
            self.use_compiled_data,
        );
        Ok(numbers.add_unit_data(locale, json)?)
    }
    pub fn add_list_data(&mut self, json: &str) -> Result<(), RenderError> {
        let lists = Self::init_lists(
            &mut self.lists,
            #[cfg(feature = "compiled_data")]
            self.use_compiled_data,
        );
        Ok(lists.add_locale_data(json)?)
    }
    fn spec_cache_mut<'a>(
        cache: &'a mut NumberCache,
        locale: &str,
        numbering_system: &str,
    ) -> &'a mut HashMap<NumberSpec, number::NumberFormat> {
        if !cache.contains_key(locale) {
            cache.insert(locale.to_owned(), HashMap::new());
        }
        let by_ns = cache.get_mut(locale).unwrap();
        if !by_ns.contains_key(numbering_system) {
            by_ns.insert(numbering_system.to_owned(), HashMap::new());
        }
        by_ns.get_mut(numbering_system).unwrap()
    }

    fn list_formatter(
        &mut self,
        locale: &str,
        width: Width,
    ) -> Result<&list::ListFormat, RenderError> {
        if !self.list_cache.contains_key(locale) {
            self.list_cache
                .insert(locale.to_owned(), [None, None, None]);
        }
        let slot = &mut self.list_cache.get_mut(locale).unwrap()[width as usize];
        if slot.is_none() {
            let lists = Self::init_lists(
                &mut self.lists,
                #[cfg(feature = "compiled_data")]
                self.use_compiled_data,
            );
            let matched = lists.negotiate(&[locale.to_owned()], false)?;
            let formatter = lists.create(
                &matched,
                &list::Options {
                    kind: list::Type::Unit,
                    style: width.list_style(),
                },
            )?;
            *slot = Some(formatter);
        }
        Ok(slot.as_ref().unwrap())
    }

    pub fn format(
        &mut self,
        configuration: &Configuration,
        locale: &str,
        numbering_system: &str,
        separator: &str,
        duration: &Duration,
    ) -> Result<String, RenderError> {
        use std::collections::hash_map::Entry;
        let mut groups: Vec<String> = Vec::with_capacity(4);
        let mut separated = false;
        let mut sign_displayed = false;
        let mut decimal_buf = [0u8; 64];
        let spec_cache = Self::spec_cache_mut(&mut self.number_cache, locale, numbering_system);
        for unit in Unit::ALL {
            let index = unit as usize;
            let options = configuration.units[index];
            let fold = matches!(
                unit,
                Unit::Seconds | Unit::Milliseconds | Unit::Microseconds
            ) && configuration.units[index + 1].style == UnitStyle::Fractional;
            let scale_digits = if fold { (9 - index) * 3 } else { 0 };
            let scale = 10_i128.pow(scale_digits as u32);
            let mut value = duration.get(unit) * scale;
            if fold {
                for next in Unit::ALL.iter().skip(index + 1) {
                    value += duration.get(*next) * 10_i128.pow(((9 - *next as usize) * 3) as u32);
                }
            }
            let minutes_between = unit == Unit::Minutes
                && separated
                && (configuration.units[Unit::Seconds as usize].display == Display::Always
                    || Unit::ALL[Unit::Seconds as usize..]
                        .iter()
                        .any(|unit| duration.get(*unit) != 0));
            if value != 0 || options.display == Display::Always || minutes_between {
                let negative_zero = !sign_displayed && value == 0 && duration.is_negative();
                let fraction = if fold {
                    configuration
                        .fractional_digits
                        .map_or(Fraction::Flexible, Fraction::Fixed)
                } else {
                    Fraction::Default
                };
                let presentation = match options.style {
                    UnitStyle::Long => Presentation::Unit(unit, Width::Long),
                    UnitStyle::Short => Presentation::Unit(unit, Width::Short),
                    UnitStyle::Narrow => Presentation::Unit(unit, Width::Narrow),
                    UnitStyle::Numeric | UnitStyle::Fractional => Presentation::Decimal(false),
                    UnitStyle::TwoDigit => Presentation::Decimal(true),
                };
                let spec = NumberSpec {
                    presentation,
                    fraction,
                    sign_never: sign_displayed,
                };
                let formatter = match spec_cache.entry(spec) {
                    Entry::Occupied(entry) => entry.into_mut(),
                    Entry::Vacant(entry) => {
                        let numbers = Self::init_numbers(
                            &mut self.numbers,
                            #[cfg(feature = "compiled_data")]
                            self.use_compiled_data,
                        );
                        let locale_owned = locale.to_owned();
                        let formatter = numbers.create(
                            std::slice::from_ref(&locale_owned),
                            &spec.options(numbering_system),
                        )?;
                        entry.insert(formatter)
                    }
                };
                let decimal =
                    format_decimal_buf(&mut decimal_buf, value, scale_digits, scale, negative_zero);
                let formatted = formatter.format(decimal)?;
                let new_group = !separated;
                if new_group {
                    groups.push(formatted);
                    separated = matches!(options.style, UnitStyle::Numeric | UnitStyle::TwoDigit);
                } else {
                    let group = groups.last_mut().ok_or(RenderError::InvalidParts)?;
                    group.push_str(separator);
                    group.push_str(&formatted);
                }
                sign_displayed = true;
            } else {
                separated = false;
            }
            if fold {
                break;
            }
        }
        let width = match configuration.style {
            Style::Long => Width::Long,
            Style::Short | Style::Digital => Width::Short,
            Style::Narrow => Width::Narrow,
        };
        let list_formatter = self.list_formatter(locale, width)?;
        if groups.is_empty() {
            return Ok(String::new());
        }
        if groups.len() == 1 {
            return Ok(groups.into_iter().next().unwrap());
        }
        Ok(list_formatter.format_str(&groups))
    }

    pub fn format_to_parts(
        &mut self,
        configuration: &Configuration,
        locale: &str,
        numbering_system: &str,
        separator: &str,
        duration: &Duration,
    ) -> Result<Vec<Part>, RenderError> {
        use std::collections::hash_map::Entry;
        // ECMA-402 §13.5.15: form groups of duration parts in unit order.
        // https://tc39.es/ecma402/#sec-partitiondurationformatpattern
        let mut groups: Vec<Vec<Part>> = Vec::with_capacity(4);
        let mut separated = false;
        let mut sign_displayed = false;
        let mut decimal_buf = [0u8; 64];
        let spec_cache = Self::spec_cache_mut(&mut self.number_cache, locale, numbering_system);
        for unit in Unit::ALL {
            let index = unit as usize;
            let options = configuration.units[index];
            // §13.5.7–8: fold fractional fields at their exact scale.
            // https://tc39.es/ecma402/#sec-computefractionaldigits
            // https://tc39.es/ecma402/#sec-nextunitfractional
            let fold = matches!(
                unit,
                Unit::Seconds | Unit::Milliseconds | Unit::Microseconds
            ) && configuration.units[index + 1].style == UnitStyle::Fractional;
            let scale_digits = if fold { (9 - index) * 3 } else { 0 };
            let scale = 10_i128.pow(scale_digits as u32);
            let mut value = duration.get(unit) * scale;
            if fold {
                for next in Unit::ALL.iter().skip(index + 1) {
                    value += duration.get(*next) * 10_i128.pow(((9 - *next as usize) * 3) as u32);
                }
            }
            // §13.5.12 step 15: include minutes between displayed hours and seconds.
            // https://tc39.es/ecma402/#sec-formatnumericunits
            let minutes_between = unit == Unit::Minutes
                && separated
                && (configuration.units[Unit::Seconds as usize].display == Display::Always
                    || Unit::ALL[Unit::Seconds as usize..]
                        .iter()
                        .any(|unit| duration.get(*unit) != 0));
            // ECMA-402 §13.5.15 step 4.h.iii and §13.5.12 steps 10–18
            // select visible fields and emit the sign once.
            // https://tc39.es/ecma402/#sec-partitiondurationformatpattern
            // https://tc39.es/ecma402/#sec-formatnumericunits
            if value != 0 || options.display == Display::Always || minutes_between {
                let negative_zero = !sign_displayed && value == 0 && duration.is_negative();
                let fraction = if fold {
                    configuration
                        .fractional_digits
                        .map_or(Fraction::Flexible, Fraction::Fixed)
                } else {
                    Fraction::Default
                };
                // ECMA-402 §§13.5.9–11 use one decimal path for numeric time
                // fields, with their resolved widths and fractional precision.
                // https://tc39.es/ecma402/#sec-formatnumerichours
                // https://tc39.es/ecma402/#sec-formatnumericminutes
                // https://tc39.es/ecma402/#sec-formatnumericseconds
                let presentation = match options.style {
                    UnitStyle::Long => Presentation::Unit(unit, Width::Long),
                    UnitStyle::Short => Presentation::Unit(unit, Width::Short),
                    UnitStyle::Narrow => Presentation::Unit(unit, Width::Narrow),
                    UnitStyle::Numeric | UnitStyle::Fractional => Presentation::Decimal(false),
                    UnitStyle::TwoDigit => Presentation::Decimal(true),
                };
                let spec = NumberSpec {
                    presentation,
                    fraction,
                    sign_never: sign_displayed,
                };
                let formatter = match spec_cache.entry(spec) {
                    Entry::Occupied(entry) => entry.into_mut(),
                    Entry::Vacant(entry) => {
                        let numbers = Self::init_numbers(
                            &mut self.numbers,
                            #[cfg(feature = "compiled_data")]
                            self.use_compiled_data,
                        );
                        let locale_owned = locale.to_owned();
                        let formatter = numbers.create(
                            std::slice::from_ref(&locale_owned),
                            &spec.options(numbering_system),
                        )?;
                        entry.insert(formatter)
                    }
                };
                let decimal =
                    format_decimal_buf(&mut decimal_buf, value, scale_digits, scale, negative_zero);
                let parts = formatter.format_to_parts(decimal)?;
                let new_group = !separated;
                if new_group {
                    groups.push(Vec::new());
                }
                let group = groups.last_mut().ok_or(RenderError::InvalidParts)?;
                // ECMA-402 §§13.5.10–11 step 2 insert separators without a unit.
                // https://tc39.es/ecma402/#sec-formatnumericminutes
                // https://tc39.es/ecma402/#sec-formatnumericseconds
                if separated {
                    group.push(Part {
                        kind: "literal",
                        value: separator.into(),
                        unit: None,
                    });
                }
                group.extend(parts.into_iter().map(|part| Part {
                    kind: part.kind,
                    value: part.value,
                    unit: Some(unit.singular()),
                }));
                if new_group {
                    separated = matches!(options.style, UnitStyle::Numeric | UnitStyle::TwoDigit);
                }
                sign_displayed = true;
            } else {
                separated = false;
            }
            if fold {
                break;
            }
        }
        // ECMA-402 §13.5.14 steps 1–6 construct a unit list, using short for digital.
        // https://tc39.es/ecma402/#sec-listformatparts
        let width = match configuration.style {
            Style::Long => Width::Long,
            Style::Short | Style::Digital => Width::Short,
            Style::Narrow => Width::Narrow,
        };
        let list_formatter = self.list_formatter(locale, width)?;
        if groups.is_empty() {
            return Ok(Vec::new());
        }
        if groups.len() == 1 {
            return Ok(groups.into_iter().next().unwrap());
        }
        // Contextual Spanish/Hebrew list rules inspect at most the first 3 chars of the last item.
        let mut last_prefix_buf = [0u8; 16];
        let mut last_prefix_len = 0;
        let mut last_chars = 0;
        if let Some(last_group) = groups.last() {
            'collect_prefix: for part in last_group {
                for ch in part.value.chars() {
                    let len = ch.len_utf8();
                    if last_prefix_len + len > last_prefix_buf.len() || last_chars >= 4 {
                        break 'collect_prefix;
                    }
                    ch.encode_utf8(&mut last_prefix_buf[last_prefix_len..]);
                    last_prefix_len += len;
                    last_chars += 1;
                }
            }
        }
        let last_prefix =
            unsafe { std::str::from_utf8_unchecked(&last_prefix_buf[..last_prefix_len]) };
        let total_parts: usize = groups.iter().map(Vec::len).sum();
        let mut output = Vec::with_capacity(total_parts + groups.len());
        let mut slots: Vec<Option<Vec<Part>>> = groups.into_iter().map(Some).collect();
        let mut valid = true;
        list_formatter.visit_indices(slots.len(), last_prefix, |piece| match piece {
            list::ListPiece::Element(index) => {
                if let Some(group) = slots.get_mut(index).and_then(Option::take) {
                    output.extend(group);
                } else {
                    valid = false;
                }
            }
            list::ListPiece::Literal(value) => {
                output.push(Part {
                    kind: "literal",
                    value: value.to_owned(),
                    unit: None,
                });
            }
        });
        if !valid || slots.iter().any(Option::is_some) {
            return Err(RenderError::InvalidParts);
        }
        Ok(output)
    }
}
