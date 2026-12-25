use crate::{
    Error, Grouping, NumberFormat, Part, ResolvedOptions,
    data::{Compact, LocaleData, Plurals, PreparedPattern, Unit},
    metadata,
    numeric::Numeric,
    options::digit_error,
};
use icu_properties::{
    CodePointMapData,
    props::{GeneralCategory, GeneralCategoryGroup},
};
use std::{borrow::Cow, fmt::Write as _, sync::Arc};

#[inline]
pub(crate) fn is_unicode_symbol(ch: char) -> bool {
    if ch.is_ascii() {
        return matches!(ch, '$' | '+' | '<' | '=' | '>' | '^' | '`' | '|' | '~');
    }
    GeneralCategoryGroup::Symbol.contains(CodePointMapData::<GeneralCategory>::new().get(ch))
}

pub(crate) fn compute_currency_spacing(
    data: &LocaleData,
    resolved: &ResolvedOptions,
    system: &str,
    currency: Option<&crate::data::Currency>,
) -> (bool, bool) {
    if resolved.style != "currency" || resolved.currency_display == Some("name") {
        return (false, false);
    }
    let Some(currency_data) = data.numbers.currency.get(system) else {
        return (false, false);
    };
    let spacing = &currency_data.currency_spacing;
    if spacing.before_insert_between.is_empty() && spacing.after_insert_between.is_empty() {
        return (false, false);
    }
    let currency_code = resolved.currency.as_deref().unwrap_or("");
    let currency_label = match resolved.currency_display {
        Some("code") => currency_code,
        Some("symbol") => currency
            .map(|value| value.symbol.as_str())
            .unwrap_or(currency_code),
        _ => currency
            .map(|value| value.narrow.as_str())
            .unwrap_or(currency_code),
    };
    let before = !spacing.before_insert_between.is_empty()
        && !currency_label.chars().next().is_some_and(is_unicode_symbol);
    let after = !spacing.after_insert_between.is_empty()
        && !currency_label.chars().last().is_some_and(is_unicode_symbol);
    (before, after)
}

struct StackBuf {
    bytes: [u8; 64],
    len: usize,
}
impl StackBuf {
    #[inline]
    fn new() -> Self {
        Self {
            bytes: [0u8; 64],
            len: 0,
        }
    }
    #[inline]
    fn as_slice(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}
impl std::fmt::Write for StackBuf {
    #[inline]
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let src = s.as_bytes();
        if self.len + src.len() > self.bytes.len() {
            return Err(std::fmt::Error);
        }
        self.bytes[self.len..self.len + src.len()].copy_from_slice(src);
        self.len += src.len();
        Ok(())
    }
}

struct StackOut<'a> {
    buf: &'a mut [u8],
    len: usize,
    overflow: Option<String>,
}

impl<'a> StackOut<'a> {
    #[inline]
    fn new(buf: &'a mut [u8]) -> Self {
        Self {
            buf,
            len: 0,
            overflow: None,
        }
    }
    #[inline]
    fn finish(self) -> Result<usize, String> {
        match self.overflow {
            Some(s) => Err(s),
            None => Ok(self.len),
        }
    }
    #[inline]
    fn push_str(&mut self, s: &str) {
        if let Some(overflow) = self.overflow.as_mut() {
            overflow.push_str(s);
            return;
        }
        let src = s.as_bytes();
        let next = self.len + src.len();
        if next <= self.buf.len() {
            self.buf[self.len..next].copy_from_slice(src);
            self.len = next;
        } else {
            let mut owned = String::with_capacity(next + 16);
            // SAFETY: only valid UTF-8 strings and ASCII bytes are pushed into `self.buf`.
            owned.push_str(unsafe { std::str::from_utf8_unchecked(&self.buf[..self.len]) });
            owned.push_str(s);
            self.overflow = Some(owned);
        }
    }
    #[inline]
    fn push_ascii(&mut self, b: u8) {
        if let Some(overflow) = self.overflow.as_mut() {
            overflow.push(b as char);
            return;
        }
        if self.len < self.buf.len() {
            self.buf[self.len] = b;
            self.len += 1;
        } else {
            let mut owned = String::with_capacity(self.len + 16);
            // SAFETY: only valid UTF-8 strings and ASCII bytes are pushed into `self.buf`.
            owned.push_str(unsafe { std::str::from_utf8_unchecked(&self.buf[..self.len]) });
            owned.push(b as char);
            self.overflow = Some(owned);
        }
    }
}

fn is_number_digit(b: u8) -> bool {
    b == b'#' || b == b'0'
}

// Equivalent to `[#0](?:[.,][#0]+)*`.
fn find_number(s: &str, from: usize) -> Option<(usize, usize)> {
    let bytes = s.as_bytes();
    let mut i = from;
    while i < bytes.len() {
        if is_number_digit(bytes[i]) {
            let start = i;
            let mut end = i + 1;
            while end + 1 < bytes.len()
                && (bytes[end] == b'.' || bytes[end] == b',')
                && is_number_digit(bytes[end + 1])
            {
                end += 2;
                while end < bytes.len() && is_number_digit(bytes[end]) {
                    end += 1;
                }
            }
            return Some((start, end));
        }
        i += 1;
    }
    None
}

fn replace_all_numbers(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut pos = 0;
    while let Some((start, end)) = find_number(s, pos) {
        out.push_str(&s[pos..start]);
        out.push_str("{0}");
        pos = end;
    }
    out.push_str(&s[pos..]);
    out
}

// Equivalent to `'(.)'` -> `$1`.
fn unquote_single_chars(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        if ch == '\'' {
            let rest = &s[i + 1..];
            let mut inner = rest.char_indices();
            if let Some((_, c)) = inner.next()
                && c != '\n'
                && let Some((close_rel, '\'')) = inner.next()
            {
                out.push(c);
                let after = i + 1 + close_rel + 1;
                while let Some(&(next_i, _)) = chars.peek() {
                    if next_i < after {
                        chars.next();
                    } else {
                        break;
                    }
                }
                continue;
            }
        }
        out.push(ch);
    }
    out
}

// Equivalent to `\{c:[^}]+\}|\{approximatelySign\}|\{0\}|[¤%+\-]`.
fn next_token(s: &str, from: usize) -> Option<(usize, usize)> {
    let mut iter = s[from..].char_indices();
    while let Some((rel, ch)) = iter.next() {
        let i = from + rel;
        let rest = &s[i..];
        match ch {
            '{' => {
                if let Some(after_prefix) = rest.strip_prefix("{c:") {
                    if let Some(close) = after_prefix.find('}')
                        && close > 0
                    {
                        return Some((i, i + 3 + close + 1));
                    }
                } else if rest.starts_with("{approximatelySign}") {
                    return Some((i, i + "{approximatelySign}".len()));
                } else if rest.starts_with("{0}") {
                    return Some((i, i + 3));
                }
            }
            '¤' | '%' | '+' | '-' => return Some((i, i + ch.len_utf8())),
            _ => {}
        }
    }
    None
}

// Equivalent to `[^\s;+\-0-9¤]+` -> `{c:$0}`.
fn wrap_compact_literals(s: &str) -> String {
    let is_compact_literal =
        |c: char| !c.is_whitespace() && !matches!(c, ';' | '+' | '-' | '0'..='9' | '¤');
    let mut out = String::with_capacity(s.len() + 8);
    let mut run_start: Option<usize> = None;
    for (i, ch) in s.char_indices() {
        if is_compact_literal(ch) {
            if run_start.is_none() {
                run_start = Some(i);
            }
        } else {
            if let Some(start) = run_start.take() {
                out.push_str("{c:");
                out.push_str(&s[start..i]);
                out.push('}');
            }
            out.push(ch);
        }
    }
    if let Some(start) = run_start {
        out.push_str("{c:");
        out.push_str(&s[start..]);
        out.push('}');
    }
    out
}

// Equivalent to first match of `0+`.
fn find_zeros(s: &str) -> Option<(usize, usize)> {
    let bytes = s.as_bytes();
    let start = bytes.iter().position(|&b| b == b'0')?;
    let mut end = start + 1;
    while end < bytes.len() && bytes[end] == b'0' {
        end += 1;
    }
    Some((start, end))
}

fn replace_first_zeros(s: &str) -> String {
    match find_zeros(s) {
        Some((start, end)) => {
            let mut out = String::with_capacity(s.len() - (end - start) + 1);
            out.push_str(&s[..start]);
            out.push('0');
            out.push_str(&s[end..]);
            out
        }
        None => s.to_owned(),
    }
}

// Equivalent to `\{[01]\}`.
fn next_currency_slot(s: &str, from: usize) -> Option<(usize, usize)> {
    let bytes = s.as_bytes();
    let mut i = from;
    while i + 2 < bytes.len() {
        if bytes[i] == b'{'
            && (bytes[i + 1] == b'0' || bytes[i + 1] == b'1')
            && bytes[i + 2] == b'}'
        {
            return Some((i, i + 3));
        }
        i += 1;
    }
    None
}

// Equivalent to `\s*\{0\}\s*`.
fn next_unit_slot(s: &str, from: usize) -> Option<(usize, usize)> {
    let rel = s[from..].find("{0}")?;
    let slot_start = from + rel;
    let mut start = slot_start;
    for (idx, ch) in s[from..slot_start].char_indices().rev() {
        if ch.is_whitespace() {
            start = from + idx;
        } else {
            break;
        }
    }
    let mut end = slot_start + 3;
    for (idx, ch) in s[slot_start + 3..].char_indices() {
        if ch.is_whitespace() {
            end = slot_start + 3 + idx + ch.len_utf8();
        } else {
            break;
        }
    }
    Some((start, end))
}

enum Pattern<'a> {
    Generated(&'a [usize], &'a [(String, String)]),
    Cached(Arc<PreparedPattern>),
}
impl Pattern<'_> {
    fn parts(&self) -> (&[usize], &[(String, String)]) {
        match self {
            Self::Generated(plan, tokens) => (plan, tokens),
            Self::Cached(pattern) => (&pattern.plan, &pattern.tokens),
        }
    }
}

// Stream notation into the style's number slot without a composed-plan allocation or lock.
struct PatternTokens<'a> {
    remaining: &'a [usize],
    tokens: &'a [(String, String)],
    notation: Option<(&'a [usize], &'a [(String, String)])>,
    inner: &'a [usize],
}
impl<'a> Iterator for PatternTokens<'a> {
    type Item = &'a (String, String);
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some((id, remaining)) = self.inner.split_first() {
                self.inner = remaining;
                return Some(&self.notation?.1[*id]);
            }
            let (id, remaining) = self.remaining.split_first()?;
            self.remaining = remaining;
            let token = &self.tokens[*id];
            if let Some((plan, _)) = self.notation.filter(|_| token.0 == "number") {
                self.inner = &plan[2..];
            } else {
                return Some(token);
            }
        }
    }
}

pub(crate) struct Rendered {
    rounded: Numeric,
    text: String,
    exponent: i64,
    magnitude: i64,
    pub(crate) sign: i8,
}
fn missing(name: &str) -> Error {
    Error::InvalidData(format!("Missing number data: {name}"))
}
fn approximate(pattern: &str, sign: i8) -> String {
    let position = if sign == 0 {
        None
    } else {
        pattern.find(if sign > 0 { '+' } else { '-' })
    };
    match position {
        Some(position) => format!(
            "{}{{approximatelySign}}{}",
            &pattern[..position],
            &pattern[position..]
        ),
        None => format!("{{approximatelySign}}{pattern}"),
    }
}
fn signed(pattern: &str, sign: i8, approximately: bool) -> String {
    let (positive, negative) = pattern
        .split_once(';')
        .map(|(a, b)| (a.to_owned(), b.split(';').next().unwrap().to_owned()))
        .unwrap_or_else(|| (pattern.to_owned(), format!("-{pattern}")));
    if sign == 0 && approximately && negative.contains('-') {
        return negative.replacen('-', "{approximatelySign}", 1);
    }
    let result = match sign {
        -1 => negative,
        1 => {
            if negative.contains('-') {
                negative.replace('-', "+")
            } else {
                format!("+{positive}")
            }
        }
        _ => positive,
    };
    if approximately {
        approximate(&result, sign)
    } else {
        result
    }
}
fn legacy_plan(
    pattern: &str,
    sign: i8,
    approximately: bool,
    compact: bool,
) -> Result<PreparedPattern, Error> {
    let mut pattern = if compact {
        let pattern = signed(pattern, sign, false);
        let pattern = wrap_compact_literals(&pattern);
        let pattern = replace_first_zeros(&pattern);
        if approximately {
            approximate(&pattern, sign)
        } else {
            pattern
        }
    } else {
        signed(pattern, sign, approximately)
    };
    let number = match find_number(&pattern, 0) {
        Some((start, end)) => &pattern[start..end],
        None if compact => "0",
        None => return Err(missing("number pattern")),
    };
    let mut groups = number.split('.').next().unwrap().rsplit(',');
    let last = groups.next().unwrap();
    let grouping = match groups.next() {
        None => [3, 3],
        Some(previous) => [
            last.len(),
            if groups.next().is_some() {
                previous.len()
            } else {
                last.len()
            },
        ],
    };
    pattern = replace_all_numbers(&pattern);
    pattern = unquote_single_chars(&pattern);
    let mut parts = Vec::new();
    let mut end = 0;
    while let Some((token_start, token_end)) = next_token(&pattern, end) {
        if token_start > end {
            parts.push(("literal".into(), pattern[end..token_start].into()));
        }
        let token = &pattern[token_start..token_end];
        let (kind, value) = match token {
            "{0}" => ("number", ""),
            "{approximatelySign}" => ("approximatelySign", ""),
            "-" => ("minusSign", ""),
            "+" => ("plusSign", ""),
            "%" => ("percentSign", ""),
            "¤" => ("currency", ""),
            token => ("compact", &token[3..token.len() - 1]),
        };
        parts.push((kind.into(), value.into()));
        end = token_end;
    }
    if end < pattern.len() {
        parts.push(("literal".into(), pattern[end..].into()));
    }
    Ok(PreparedPattern {
        plan: grouping.into_iter().chain(0..parts.len()).collect(),
        tokens: parts,
    })
}

fn unit_forms<'a>(unit: &'a Unit, style: &str) -> &'a Plurals {
    match style {
        "long" => &unit.long,
        "narrow" => &unit.narrow,
        _ => &unit.short,
    }
}

impl NumberFormat {
    fn compact_map(&self) -> Result<&Compact, Error> {
        if let Some(compact) = self.compact.as_deref() {
            return Ok(compact);
        }
        let decimal = self
            .data
            .numbers
            .decimal
            .get(&self.system)
            .ok_or_else(|| missing("decimal"))?;
        Ok(if self.resolved.compact_display == Some("long") {
            &decimal.long
        } else {
            &decimal.short
        })
    }
    fn compact_rules(&self, magnitude: i64) -> Result<Option<&Plurals>, Error> {
        if magnitude < 0 {
            return Ok(None);
        }
        let map = self.compact_map()?;
        let Some((largest, rules)) = map.last_key_value() else {
            return Ok(None);
        };
        if magnitude > largest.len() as i64 - 1 {
            return Ok(Some(rules));
        }
        Ok(map
            .iter()
            .find(|(key, _)| key.len() as i64 - 1 == magnitude)
            .map(|(_, rules)| rules))
    }
    // ECMA-402 §16.5.13 selects scale by notation and locale data.
    // https://tc39.es/ecma402/#sec-computeexponentformagnitude
    fn exponent(&self, magnitude: i64) -> Result<i64, Error> {
        Ok(match self.resolved.notation {
            "scientific" => magnitude,
            "engineering" => magnitude.div_euclid(3) * 3,
            "compact" => {
                let map = self.compact_map()?;
                let Some(rules) = self.compact_rules(magnitude)? else {
                    return Ok(0);
                };
                let pattern = rules.get("other").ok_or_else(|| missing("compact other"))?;
                if pattern == "0" {
                    return Ok(0);
                }
                let zeros = find_zeros(pattern)
                    .map(|(start, end)| end - start)
                    .unwrap_or(1);
                let maximum = map
                    .last_key_value()
                    .map(|(key, _)| key.len() as i64 - 1)
                    .unwrap_or(magnitude);
                magnitude.min(maximum) - zeros as i64 + 1
            }
            _ => 0,
        })
    }
    fn category(&self, value: &Numeric, formatted: Option<&str>) -> Result<&'static str, Error> {
        if value.special.is_some() {
            return Ok("other");
        }
        // ECMA-402 §16.5.3, steps 5.b–d and 9.g–k. LDML plural operands
        // depend on the exact decimal and its visible trailing zeros.
        // https://tc39.es/ecma402/#sec-partitionnumberpattern
        // https://unicode.org/reports/tr35/tr35-numbers.html#Language_Plural_Rules
        let rounded;
        let formatted = match formatted {
            Some(text) => text,
            None => {
                rounded = self
                    .plural_digits
                    .format_string(&value.text()?)
                    .map_err(digit_error)?;
                &rounded
            }
        };
        self.data
            .plurals
            .select_rounded(formatted, 0, false)
            .map_err(|error| Error::InvalidData(error.to_string()))
    }
    fn name_category(&self, number: &Rendered) -> Result<&'static str, Error> {
        if number.exponent == 0 {
            return self.category(&number.rounded, Some(&number.text));
        }
        let mut expanded = number.rounded.clone();
        expanded.shift(number.exponent)?;
        if self.resolved.notation == "compact" {
            return self.category(&expanded, None);
        }
        // The scientific mantissa is already rounded. Move the decimal point
        // before counting visible fraction digits for the unit or currency name.
        // https://unicode.org/reports/tr35/tr35-numbers.html#Scientific_Notation
        // https://unicode.org/reports/tr35/tr35-numbers.html#Operands
        self.category(&expanded, Some(&expanded.exact_text()?))
    }
    fn select<'a>(category: &str, rules: &'a Plurals) -> Result<&'a str, Error> {
        rules
            .get(category)
            .or_else(|| rules.get("other"))
            .ok_or_else(|| missing("plural other"))
    }
    pub(crate) fn render(&self, input: &Numeric) -> Result<Rendered, Error> {
        let symbols = self
            .data
            .numbers
            .symbols
            .get(&self.system)
            .ok_or_else(|| missing("symbols"))?;
        let (rounded, text, exponent, magnitude) = if let Some(special) = input.special {
            (
                input.clone(),
                if special == "NaN" {
                    symbols.nan.clone()
                } else {
                    symbols.infinity.clone()
                },
                0,
                0,
            )
        } else {
            let mut number = input.clone();
            if self.resolved.style == "percent" {
                number.shift(2)?;
            }
            // ECMA-402 §16.5.12 rechecks scale after rounding can change magnitude.
            // https://tc39.es/ecma402/#sec-computeexponent
            let mut magnitude = number.magnitude();
            let mut exponent = if number.zero() {
                0
            } else {
                self.exponent(magnitude)?
            };
            let mut reusable = None;
            // Standard notation keeps exponent zero, so rounding cannot change it.
            if !number.zero() && self.resolved.notation != "standard" {
                let mut preview = number.clone();
                preview.negative = false;
                preview.shift(-exponent)?;
                let text = self
                    .resolved
                    .digits
                    .format_string(&preview.text()?)
                    .map_err(digit_error)?;
                let preview = Numeric::parse(&text)?;
                let preview_exponent = exponent;
                if !preview.zero() && preview.magnitude() != magnitude - exponent {
                    magnitude += 1;
                    exponent = self.exponent(magnitude)?;
                }
                // Negative inputs can use different directed rounding in the final pass.
                if !number.negative
                    && exponent == preview_exponent
                    && input.digit_count == 0
                    && input.fraction_digit_count == 0
                {
                    reusable = Some((preview, text));
                }
            }
            let (mut rounded, text) = if let Some(result) = reusable {
                result
            } else {
                number.shift(-exponent)?;
                let text = self
                    .resolved
                    .digits
                    .format_string_with_precision(
                        &number.text()?,
                        input.digit_count,
                        input.fraction_digit_count,
                    )
                    .map_err(digit_error)?;
                (Numeric::parse(&text)?, text)
            };
            rounded.negative = input.negative;
            (rounded, text, exponent, magnitude)
        };
        let nan = rounded.special == Some("NaN");
        let sign = match self.resolved.sign_display {
            "never" => 0,
            "always" => {
                if rounded.negative && !nan {
                    -1
                } else {
                    1
                }
            }
            "exceptZero" => {
                if nan || rounded.zero() {
                    0
                } else if rounded.negative {
                    -1
                } else {
                    1
                }
            }
            "negative" => {
                if rounded.negative && !rounded.zero() && !nan {
                    -1
                } else {
                    0
                }
            }
            _ => {
                if rounded.negative && !nan {
                    -1
                } else {
                    0
                }
            }
        };
        Ok(Rendered {
            rounded,
            text,
            exponent,
            magnitude,
            sign,
        })
    }
    fn mapped<'a>(&self, input: &'a str) -> Result<Cow<'a, str>, Error> {
        if self.resolved.numbering_system == "latn" {
            return Ok(Cow::Borrowed(input));
        }
        let metadata = metadata::load()?;
        let Some(digits) = metadata.digits.get(&self.resolved.numbering_system) else {
            return Ok(Cow::Borrowed(input));
        };
        let mut output = String::new();
        for value in input.chars() {
            if let Some(digit) = value
                .to_digit(10)
                .and_then(|index| digits.get(index as usize))
            {
                output.push_str(digit);
            } else {
                output.push(value);
            }
        }
        Ok(Cow::Owned(output))
    }
    fn grouped(&self, integer_len: usize, primary: usize) -> bool {
        let grouping = self.resolved.use_grouping;
        let minimum = if grouping == Grouping::Min2 {
            2
        } else {
            self.data.numbers.minimum_grouping_digits
        };
        grouping != Grouping::Disabled
            && (grouping == Grouping::Always || integer_len >= primary.saturating_add(minimum))
    }
    // ECMA-402 §16.5.4 groups digits and substitutes locale symbols.
    // https://tc39.es/ecma402/#sec-partitionnotationsubpattern
    fn visit_number_parts(
        &self,
        number: &Rendered,
        grouping: [usize; 2],
        mut visit: impl FnMut(&'static str, Cow<'_, str>),
    ) -> Result<(), Error> {
        if let Some(special) = number.rounded.special {
            visit(
                if special == "NaN" { "nan" } else { "infinity" },
                Cow::Borrowed(&number.text),
            );
            return Ok(());
        }
        let symbols = &self.data.numbers.symbols[&self.system];
        let (integer, fraction) = number
            .text
            .split_once('.')
            .map(|(integer, fraction)| (integer, Some(fraction)))
            .unwrap_or((&number.text, None));
        let [primary, secondary] = grouping;
        if self.grouped(integer.len(), primary) {
            if primary == 0 || secondary == 0 {
                return Err(Error::InvalidData("Empty number grouping interval".into()));
            }
            let leading = integer.len().saturating_sub(primary);
            let first = if leading == 0 {
                integer.len()
            } else {
                1 + (leading - 1) % secondary
            };
            let separator = if self.resolved.style == "currency" {
                symbols.currency_group.as_ref().unwrap_or(&symbols.group)
            } else {
                &symbols.group
            };
            let mut start = 0;
            let mut end = first;
            while start < integer.len() {
                if start != 0 {
                    visit("group", Cow::Borrowed(separator));
                }
                visit("integer", self.mapped(&integer[start..end])?);
                start = end;
                let remaining = integer.len() - start;
                end += if remaining > primary {
                    secondary
                } else {
                    remaining
                };
            }
        } else {
            visit("integer", self.mapped(integer)?);
        }
        if let Some(fraction) = fraction {
            let separator = if self.resolved.style == "currency" {
                symbols
                    .currency_decimal
                    .as_ref()
                    .unwrap_or(&symbols.decimal)
            } else {
                &symbols.decimal
            };
            visit("decimal", Cow::Borrowed(separator));
            visit("fraction", self.mapped(fraction)?);
        }
        if matches!(self.resolved.notation, "scientific" | "engineering") {
            visit("exponentSeparator", Cow::Borrowed(&symbols.exponential));
            if number.exponent < 0 {
                visit("exponentMinusSign", Cow::Borrowed(&symbols.minus_sign));
            }
            visit(
                "exponentInteger",
                self.mapped(&number.exponent.unsigned_abs().to_string())?,
            );
        }
        Ok(())
    }
    fn number_parts(&self, number: &Rendered, grouping: [usize; 2]) -> Result<Vec<Part>, Error> {
        let mut parts = Vec::new();
        self.visit_number_parts(number, grouping, |kind, value| {
            parts.push(Part::new(kind, value));
        })?;
        Ok(parts)
    }
    pub(crate) fn partition(&self, input: &Numeric) -> Result<Vec<Part>, Error> {
        self.partition_rendered(&self.render(input)?)
    }

    // ECMA-402 §16.5.19 chooses a position and inserts into the original parts.
    // https://tc39.es/ecma402/#sec-formatapproximately
    pub(crate) fn insert_approximate_sign(
        &self,
        parts: &mut Vec<Part>,
        number: &Rendered,
    ) -> Result<(), Error> {
        let symbol = &self.data.numbers.symbols[&self.system].approximately_sign;
        if symbol.is_empty() {
            return Ok(());
        }
        let plan = self.style_plan(number.sign, true)?;
        let (ids, tokens) = plan.parts();
        let number_part = |kind: &str| {
            matches!(
                kind,
                "integer"
                    | "group"
                    | "decimal"
                    | "fraction"
                    | "exponentSeparator"
                    | "exponentMinusSign"
                    | "exponentInteger"
                    | "compact"
                    | "nan"
                    | "infinity"
            )
        };
        let find_part = |kind: &str, value: &str, start: usize| {
            parts[start..]
                .iter()
                .position(|part| {
                    if kind == "number" {
                        number_part(part.kind)
                    } else {
                        part.kind == kind && (kind != "literal" || part.value == value)
                    }
                })
                .map(|index| start + index)
        };
        let mut start = 0;
        let mut position = 0;
        let mut after_sign = false;
        for id in &ids[2..] {
            let (kind, value) = &tokens[*id];
            if kind == "approximatelySign" {
                after_sign = true;
                position = start;
                continue;
            }
            if let Some(index) = find_part(kind, value, start) {
                if after_sign {
                    position = index;
                    break;
                }
                start = index + 1;
                if kind == "number" {
                    while start < parts.len() && number_part(parts[start].kind) {
                        start += 1;
                    }
                }
            }
        }
        parts.insert(position, Part::new("approximatelySign", symbol));
        Ok(())
    }

    /// Format standard decimal parts and select cardinal rules from the same
    /// rounded value. RelativeTimeFormat uses identical default digit options
    /// for its number and plural formatters.
    pub fn format_decimal_with_plural(
        &self,
        value: &str,
        rules: &formatjs_intl_pluralrules::LocaleRules,
    ) -> Result<(Vec<Part>, &'static str), Error> {
        let (number, category) = self.decimal_with_plural(value, rules)?;
        Ok((self.partition_rendered(&number)?, category))
    }

    /// Avoid owned number parts when the consumer only needs text and its plural.
    pub fn format_decimal_string_with_plural(
        &self,
        value: &str,
        rules: &formatjs_intl_pluralrules::LocaleRules,
    ) -> Result<(String, &'static str), Error> {
        let (mut number, category) = self.decimal_with_plural(value, rules)?;
        let standard = self.data.numbers.decimal[&self.system].standard == "#,##0.###";
        if standard
            && self.resolved.numbering_system == "latn"
            && number.sign == 0
            && number.rounded.special.is_none()
        {
            let integer_len = number.text.find('.').unwrap_or(number.text.len());
            // One possible group insertion; larger numbers retain linear traversal.
            if integer_len <= 6 {
                let symbols = &self.data.numbers.symbols[&self.system];
                if integer_len < number.text.len() && symbols.decimal != "." {
                    number
                        .text
                        .replace_range(integer_len..integer_len + 1, &symbols.decimal);
                }
                if integer_len > 3 && self.grouped(integer_len, 3) {
                    number
                        .text
                        .reserve(32usize.saturating_sub(number.text.len()));
                    number.text.insert_str(integer_len - 3, &symbols.group);
                }
                return Ok((number.text, category));
            }
        }
        let mut text = String::with_capacity(32);
        if standard {
            let symbols = &self.data.numbers.symbols[&self.system];
            if number.sign < 0 {
                text.push_str(&symbols.minus_sign);
            } else if number.sign > 0 {
                text.push_str(&symbols.plus_sign);
            }
            self.visit_number_parts(&number, [3, 3], |_, value| {
                text.push_str(&value);
            })?;
        } else {
            for part in self.partition_rendered(&number)? {
                text.push_str(&part.value);
            }
        }
        Ok((text, category))
    }

    fn decimal_with_plural(
        &self,
        value: &str,
        rules: &formatjs_intl_pluralrules::LocaleRules,
    ) -> Result<(Rendered, &'static str), Error> {
        if self.resolved.style != "decimal" || self.resolved.notation != "standard" {
            return Err(Error::Range("Expected standard decimal formatting"));
        }
        let number = self.render(&Numeric::parse(value)?)?;
        let category = rules
            .select_rounded(number.rounded.special.unwrap_or(&number.text), 0, false)
            .map_err(|error| Error::InvalidData(error.to_string()))?;
        Ok((number, category))
    }

    fn style_plan(&self, sign: i8, approximately: bool) -> Result<Pattern<'_>, Error> {
        if let (Some(ids), Some(patterns)) = (&self.style_plans, &self.data.numbers.pattern_plans) {
            let index = (if sign < 0 {
                1
            } else if sign > 0 {
                2
            } else {
                0
            }) + if approximately { 3 } else { 0 };
            return Ok(Pattern::Generated(
                &patterns.plans[ids[index]],
                &patterns.tokens,
            ));
        }
        self.pattern_plan(self.style_pattern(), sign, approximately, false)
    }
    fn pattern_plan<'a>(
        &'a self,
        pattern: &str,
        sign: i8,
        approximately: bool,
        compact: bool,
    ) -> Result<Pattern<'a>, Error> {
        let index = match sign {
            -1 => 1,
            1 => 2,
            _ => 0,
        } + if approximately { 3 } else { 0 };
        let generated = self
            .data
            .numbers
            .pattern_plans
            .as_ref()
            .and_then(|patterns| {
                let table = if compact {
                    &patterns.compact
                } else {
                    &patterns.standard
                };
                table
                    .get(pattern)
                    .and_then(|ids| ids.get(index))
                    .and_then(|id| patterns.plans.get(*id))
                    .map(|plan| (plan, patterns.tokens.as_slice()))
            });
        let legacy = match generated {
            Some((plan, tokens)) => return Ok(Pattern::Generated(plan, tokens)),
            None => {
                let key = (pattern.to_owned(), sign, approximately, compact);
                let cached = self
                    .data
                    .legacy_patterns
                    .read()
                    .map_err(|_| missing("pattern lock"))?
                    .get(&key)
                    .cloned();
                match cached {
                    Some(plan) => plan,
                    None => {
                        let plan = Arc::new(legacy_plan(pattern, sign, approximately, compact)?);
                        self.data
                            .legacy_patterns
                            .write()
                            .map_err(|_| missing("pattern lock"))?
                            .entry(key)
                            .or_insert(plan)
                            .clone()
                    }
                }
            }
        };
        Ok(Pattern::Cached(legacy))
    }
    pub(crate) fn partition_rendered(&self, number: &Rendered) -> Result<Vec<Part>, Error> {
        let options = &self.resolved;
        let symbols = &self.data.numbers.symbols[&self.system];
        // This CLDR pattern has only a number slot. Skip pattern tokenization;
        // rounding, grouping, digit mapping and sign choice still use common code.
        if options.style == "decimal"
            && options.notation == "standard"
            && self.data.numbers.decimal[&self.system].standard == "#,##0.###"
        {
            let mut parts = self.number_parts(number, [3, 3])?;
            if number.sign < 0 {
                parts.insert(0, Part::new("minusSign", symbols.minus_sign.clone()));
            } else if number.sign > 0 {
                parts.insert(0, Part::new("plusSign", symbols.plus_sign.clone()));
            }
            return Ok(parts);
        }
        let compact = if options.notation == "compact" && number.magnitude != 0 {
            // ECMA-402 §16.5.11 step 6 selects the locale's compact pattern.
            // LDML compact formatting steps 7–8 use the rendered mantissa.
            // https://tc39.es/ecma402/#sec-getnotationsubpattern
            // https://unicode.org/reports/tr35/tr35-numbers.html#Compact_Number_Formats
            self.compact_rules(number.magnitude)?
                .map(|rules| {
                    // An explicit pattern for exactly 1 precedes the plural categories.
                    // https://unicode.org/reports/tr35/tr35-numbers.html#Explicit_0_1_rules
                    if number.rounded.is_one()
                        && let Some(pattern) = rules.get("1")
                    {
                        return Ok(pattern);
                    }
                    Self::select(self.category(&number.rounded, Some(&number.text))?, rules)
                })
                .transpose()?
                .filter(|pattern| *pattern != "0")
        } else {
            None
        };
        let style = self.style_plan(number.sign, false)?;
        let notation = compact
            .map(|pattern| self.pattern_plan(pattern, 0, false, true))
            .transpose()?;
        let (style_plan, style_tokens) = style.parts();
        let mut tokens = PatternTokens {
            remaining: &style_plan[2..],
            tokens: style_tokens,
            notation: notation.as_ref().map(Pattern::parts),
            inner: &[],
        }
        .peekable();
        let currency_code = options.currency.as_deref().unwrap_or("");
        let currency = self.currency.as_deref();
        let currency_label = match options.currency_display.as_deref() {
            Some("code") => currency_code,
            Some("symbol") => currency
                .map(|value| value.symbol.as_str())
                .unwrap_or(currency_code),
            _ => currency
                .map(|value| value.narrow.as_str())
                .unwrap_or(currency_code),
        };
        let spacing =
            if options.style == "currency" && options.currency_display.as_deref() != Some("name") {
                Some(&self.data.numbers.currency[&self.system].currency_spacing)
            } else {
                None
            };
        let before = spacing.filter(|_| self.currency_space_before);
        let after = spacing.filter(|_| self.currency_space_after);
        let mut inserted_before = false;
        let mut inserted_after = false;
        let mut parts = Vec::new();
        let mut previous = "";
        while let Some((kind, value)) = tokens.next() {
            let preceding = previous;
            previous = kind;

            let part = match kind.as_str() {
                "number" => {
                    parts.extend(self.number_parts(number, [style_plan[0], style_plan[1]])?);
                    continue;
                }
                "approximatelySign" => Part::new("approximatelySign", &symbols.approximately_sign),
                "minusSign" => Part::new("minusSign", &symbols.minus_sign),
                "plusSign" => Part::new("plusSign", &symbols.plus_sign),
                "percentSign" => Part::new("percentSign", &symbols.percent_sign),
                "currency" => {
                    if let Some(spacing) =
                        before.filter(|_| !inserted_before && preceding == "number")
                    {
                        parts.push(Part::new("literal", &spacing.before_insert_between));
                        inserted_before = true;
                    }
                    parts.push(Part::new("currency", currency_label));
                    if let Some(spacing) = after.filter(|_| {
                        !inserted_after && tokens.peek().is_some_and(|token| token.0 == "number")
                    }) {
                        parts.push(Part::new("literal", &spacing.after_insert_between));
                        inserted_after = true;
                    }
                    continue;
                }
                "compact" => Part::new("compact", value),
                "literal" => Part::new("literal", value),
                _ => return Err(missing("pattern token")),
            };
            parts.push(part);
        }
        if options.style == "currency" && options.currency_display.as_deref() == Some("name") {
            let category = self.name_category(number)?;
            let label = match currency {
                Some(currency) => currency
                    .display_name
                    .get(category)
                    .or_else(|| currency.display_name.get("other"))
                    .filter(|name| !name.is_empty())
                    .unwrap_or(currency_code),
                None => currency_code,
            };
            let patterns = &self.data.numbers.currency[&self.system];
            let pattern = match &patterns.unit_patterns {
                Some(rules) => Self::select(category, rules)?,
                None => &patterns.unit_pattern,
            };
            let mut output = Vec::new();
            let mut end = 0;
            while let Some((token_start, token_end)) = next_currency_slot(pattern, end) {
                if token_start > end {
                    output.push(Part::new("literal", &pattern[end..token_start]));
                }
                if &pattern[token_start..token_end] == "{0}" {
                    output.extend(parts.iter().cloned());
                } else {
                    output.push(Part::new("currency", label));
                }
                end = token_end;
            }
            if end < pattern.len() {
                output.push(Part::new("literal", &pattern[end..]));
            }
            return Ok(output);
        }
        if options.style == "unit" {
            let category = self.name_category(number)?;
            let units = self.data.units.read().map_err(|_| missing("unit lock"))?;
            let unit = options.unit.as_deref().unwrap();
            let style = options.unit_display.as_deref().unwrap();
            let unit_form = |id: &str, category: &str| {
                let forms = unit_forms(units.simple.get(id)?, style);
                forms.get(category).or_else(|| forms.get("other"))
            };
            let mut pattern = unit_form(unit, category).map(str::to_owned);
            if pattern.is_none() {
                pattern = unit
                    .split_once("-per-")
                    .and_then(|(numerator, denominator)| {
                        let numerator = unit_form(numerator, category)?;
                        let denominator_data = units.simple.get(denominator)?;
                        if let Some(per) = denominator_data.per_unit.get(style) {
                            return Some(per.replacen("{0}", numerator, 1));
                        }
                        let per = units.compound.get("per")?.get(style)?;
                        // CLDR's per derivation uses category "one" for the denominator.
                        // https://unicode.org/reports/tr35/tr35-general.html#Deriving_the_Plural_Category_of_Unit_Components
                        let denominator = unit_form(denominator, "one")?.replacen("{0}", "", 1);
                        Some(per.replacen("{0}", numerator, 1).replacen(
                            "{1}",
                            denominator.trim(),
                            1,
                        ))
                    });
            }
            // ECMA-402 §16.5.10 steps 6.d–f select a fallback for missing unit data.
            // https://tc39.es/ecma402/#sec-getnumberformatpattern
            let pattern = pattern
                .or_else(|| unit_form("fallback", category).map(str::to_owned))
                .unwrap_or_else(|| format!("{{0}} {unit}"));
            let mut output = Vec::new();
            let mut end = 0;
            while let Some((token_start, token_end)) = next_unit_slot(&pattern, end) {
                if token_start > end {
                    output.push(Part::new("unit", &pattern[end..token_start]));
                }
                let slot = &pattern[token_start..token_end];
                let index = slot.find("{0}").unwrap();
                if index > 0 {
                    output.push(Part::new("literal", &slot[..index]));
                }
                output.extend(parts.iter().cloned());
                if index + 3 < slot.len() {
                    output.push(Part::new("literal", &slot[index + 3..]));
                }
                end = token_end;
            }
            if end < pattern.len() {
                output.push(Part::new("unit", &pattern[end..]));
            }
            return Ok(output);
        }
        Ok(parts)
    }

    #[inline]
    fn fast_style_eligible(&self) -> bool {
        self.resolved.notation == "standard"
            && (matches!(self.resolved.style, "decimal" | "percent")
                || (self.resolved.style == "currency"
                    && self.resolved.currency_display != Some("name")))
    }

    #[inline]
    fn fast_digit_config(&self) -> Option<(usize, usize, usize, u8, u8)> {
        if !self.fast_style_eligible() {
            return None;
        }
        let digits = &self.resolved.digits;
        if digits.rounding_priority_code() != 0
            || digits.minimum_significant_digits().is_some()
            || digits.maximum_significant_digits().is_some()
            || digits.rounding_increment() != 1
        {
            return None;
        }
        let min_frac = digits.minimum_fraction_digits()? as usize;
        let max_frac = digits.maximum_fraction_digits()? as usize;
        let min_int = digits.minimum_integer_digits() as usize;
        let trailing_zero = digits.trailing_zero_display_code();
        if min_int > 32 || max_frac > 32 || trailing_zero > 1 {
            return None;
        }
        Some((
            min_int,
            min_frac,
            max_frac,
            digits.rounding_mode_code(),
            trailing_zero,
        ))
    }

    pub(crate) fn try_format_f64_fast(&self, value: f64) -> Result<Option<String>, Error> {
        let mut buf = [0u8; 128];
        match self.try_format_f64_fast_into(value, &mut buf)? {
            Some(Ok(len)) => {
                // SAFETY: StackOut only accepts valid UTF-8 strings and ASCII bytes.
                let s = unsafe { std::str::from_utf8_unchecked(&buf[..len]) };
                Ok(Some(s.to_owned()))
            }
            Some(Err(s)) => Ok(Some(s)),
            None => Ok(None),
        }
    }

    pub(crate) fn try_format_f64_fast_into(
        &self,
        value: f64,
        buf: &mut [u8],
    ) -> Result<Option<Result<usize, String>>, Error> {
        let mut out = StackOut::new(buf);
        if self.try_format_f64_fast_sink(value, &mut out)? {
            Ok(Some(out.finish()))
        } else {
            Ok(None)
        }
    }

    fn try_format_f64_fast_sink(&self, value: f64, out: &mut StackOut<'_>) -> Result<bool, Error> {
        if value.is_nan() {
            if !self.fast_style_eligible() {
                return Ok(false);
            }
            self.emit_fast_special_into("NaN", false, out)?;
            return Ok(true);
        }
        if value.is_infinite() {
            if !self.fast_style_eligible() {
                return Ok(false);
            }
            self.emit_fast_special_into("Infinity", value.is_sign_negative(), out)?;
            return Ok(true);
        }
        let Some(cfg) = self.fast_digit_config() else {
            return Ok(false);
        };
        let negative = value.is_sign_negative();
        if value == 0.0 {
            self.format_decimal_fast_into(negative, b"0", b"", cfg, out)?;
            return Ok(true);
        }
        let abs = value.abs();
        if abs.fract() == 0.0 && abs < 1e15 {
            let mut n = abs as u64;
            let mut buf = [0u8; 20];
            let mut pos = buf.len();
            loop {
                pos -= 1;
                buf[pos] = b'0' + (n % 10) as u8;
                n /= 10;
                if n == 0 {
                    break;
                }
            }
            self.format_decimal_fast_into(negative, &buf[pos..], b"", cfg, out)?;
            return Ok(true);
        }
        if !(1e-6..1e21).contains(&abs) {
            return Ok(false);
        }
        let mut buf = StackBuf::new();
        if write!(buf, "{abs}").is_err() {
            return Ok(false);
        }
        let bytes = buf.as_slice();
        let mut dot = None;
        for (idx, &b) in bytes.iter().enumerate() {
            match b {
                b'0'..=b'9' => {}
                b'.' if dot.is_none() => dot = Some(idx),
                _ => return Ok(false),
            }
        }
        let (int_slice, frac_slice) = match dot {
            Some(pos) => (&bytes[..pos], &bytes[pos + 1..]),
            None => (bytes, &[][..]),
        };
        if int_slice.len() > 32 || frac_slice.len() > 32 {
            return Ok(false);
        }
        self.format_decimal_fast_into(negative, int_slice, frac_slice, cfg, out)?;
        Ok(true)
    }

    pub(crate) fn try_format_str_fast(&self, value: &str) -> Result<Option<String>, Error> {
        match value {
            "NaN" => {
                if !self.fast_style_eligible() {
                    return Ok(None);
                }
                return self.emit_fast_special("NaN", false).map(Some);
            }
            "Infinity" | "+Infinity" => {
                if !self.fast_style_eligible() {
                    return Ok(None);
                }
                return self.emit_fast_special("Infinity", false).map(Some);
            }
            "-Infinity" => {
                if !self.fast_style_eligible() {
                    return Ok(None);
                }
                return self.emit_fast_special("Infinity", true).map(Some);
            }
            _ => {}
        }
        let Some(cfg) = self.fast_digit_config() else {
            return Ok(None);
        };
        let bytes = value.as_bytes();
        if bytes.is_empty() || bytes.len() > 48 {
            return Ok(None);
        }
        let (negative, rest) = match bytes[0] {
            b'-' => (true, &bytes[1..]),
            b'+' => (false, &bytes[1..]),
            _ => (false, bytes),
        };
        if rest.is_empty() {
            return Ok(None);
        }
        let mut dot = None;
        let mut has_digit = false;
        for (idx, &b) in rest.iter().enumerate() {
            match b {
                b'0'..=b'9' => has_digit = true,
                b'.' if dot.is_none() => dot = Some(idx),
                _ => return Ok(None),
            }
        }
        if !has_digit {
            return Ok(None);
        }
        let (int_slice, frac_slice) = match dot {
            Some(pos) => (&rest[..pos], &rest[pos + 1..]),
            None => (rest, &[][..]),
        };
        if int_slice.len() > 32 || frac_slice.len() > 32 {
            return Ok(None);
        }
        self.format_decimal_fast(negative, int_slice, frac_slice, cfg)
            .map(Some)
    }

    #[inline]
    fn compute_sign(&self, negative: bool, is_zero: bool, nan: bool) -> i8 {
        match self.resolved.sign_display {
            "never" => 0,
            "always" => {
                if negative && !nan {
                    -1
                } else {
                    1
                }
            }
            "exceptZero" => {
                if nan || is_zero {
                    0
                } else if negative {
                    -1
                } else {
                    1
                }
            }
            "negative" => {
                if negative && !is_zero && !nan {
                    -1
                } else {
                    0
                }
            }
            _ => {
                if negative && !nan {
                    -1
                } else {
                    0
                }
            }
        }
    }

    fn emit_fast_special(&self, special: &'static str, negative: bool) -> Result<String, Error> {
        let mut buf = [0u8; 128];
        let mut out = StackOut::new(&mut buf);
        self.emit_fast_special_into(special, negative, &mut out)?;
        Ok(match out.finish() {
            Ok(len) => unsafe { std::str::from_utf8_unchecked(&buf[..len]) }.to_owned(),
            Err(s) => s,
        })
    }

    fn emit_fast_special_into(
        &self,
        special: &'static str,
        negative: bool,
        out: &mut StackOut<'_>,
    ) -> Result<(), Error> {
        let sign = self.compute_sign(negative, false, special == "NaN");
        self.emit_fast_output_into(sign, Some(special), b"", b"", out)
    }

    fn format_decimal_fast(
        &self,
        negative: bool,
        raw_int: &[u8],
        raw_frac: &[u8],
        cfg: (usize, usize, usize, u8, u8),
    ) -> Result<String, Error> {
        let mut buf = [0u8; 128];
        let mut out = StackOut::new(&mut buf);
        self.format_decimal_fast_into(negative, raw_int, raw_frac, cfg, &mut out)?;
        Ok(match out.finish() {
            Ok(len) => unsafe { std::str::from_utf8_unchecked(&buf[..len]) }.to_owned(),
            Err(s) => s,
        })
    }

    fn format_decimal_fast_into(
        &self,
        negative: bool,
        raw_int: &[u8],
        raw_frac: &[u8],
        (min_int, min_frac, max_frac, rounding_mode, trailing_zero): (usize, usize, usize, u8, u8),
        out: &mut StackOut<'_>,
    ) -> Result<(), Error> {
        let mut int_buf = [b'0'; 64];
        let mut frac_buf = [b'0'; 64];

        let int_start_raw = raw_int
            .iter()
            .position(|&b| b != b'0')
            .unwrap_or(raw_int.len());
        let trimmed_int = &raw_int[int_start_raw..];

        let mut int_end = 32;
        if !trimmed_int.is_empty() {
            int_buf[int_end..int_end + trimmed_int.len()].copy_from_slice(trimmed_int);
            int_end += trimmed_int.len();
        }
        let mut frac_src = raw_frac;

        if self.resolved.style == "percent" {
            for _ in 0..2 {
                let d = if let Some((&first, rest)) = frac_src.split_first() {
                    frac_src = rest;
                    first
                } else {
                    b'0'
                };
                if int_end > 32 || d != b'0' {
                    int_buf[int_end] = d;
                    int_end += 1;
                }
            }
        }
        if int_end == 32 {
            int_buf[32] = b'0';
            int_end = 33;
        }
        let mut int_start = 32;

        let kept_frac = frac_src.len().min(max_frac);
        if kept_frac > 0 {
            frac_buf[..kept_frac].copy_from_slice(&frac_src[..kept_frac]);
        }
        let mut frac_len = kept_frac;

        if frac_src.len() > max_frac {
            let first_discarded = frac_src[max_frac];
            let has_nonzero_after = frac_src[max_frac + 1..].iter().any(|&b| b != b'0');
            let has_any_discarded = first_discarded != b'0' || has_nonzero_after;
            let is_half = first_discarded == b'5' && !has_nonzero_after;
            let gt_half = first_discarded > b'5' || (first_discarded == b'5' && has_nonzero_after);
            let round_up = match rounding_mode {
                0 => first_discarded >= b'5',           // HalfExpand
                1 => !negative && has_any_discarded,    // Ceil
                2 => negative && has_any_discarded,     // Floor
                3 => has_any_discarded,                 // Expand
                4 => false,                             // Trunc
                5 => gt_half || (is_half && !negative), // HalfCeil
                6 => gt_half || (is_half && negative),  // HalfFloor
                7 => gt_half,                           // HalfTrunc
                8 => {
                    let last_digit = if max_frac > 0 {
                        frac_buf[max_frac - 1]
                    } else {
                        int_buf[int_end - 1]
                    };
                    gt_half || (is_half && ((last_digit - b'0') & 1) == 1)
                } // HalfEven
                _ => false,
            };
            if round_up {
                let mut carry = true;
                for b in frac_buf[..frac_len].iter_mut().rev() {
                    if *b < b'9' {
                        *b += 1;
                        carry = false;
                        break;
                    }
                    *b = b'0';
                }
                if carry {
                    for b in int_buf[int_start..int_end].iter_mut().rev() {
                        if *b < b'9' {
                            *b += 1;
                            carry = false;
                            break;
                        }
                        *b = b'0';
                    }
                    if carry {
                        int_start -= 1;
                        int_buf[int_start] = b'1';
                    }
                }
            }
        }

        while frac_len > min_frac && frac_buf[frac_len - 1] == b'0' {
            frac_len -= 1;
        }
        if frac_len < min_frac {
            frac_buf[frac_len..min_frac].fill(b'0');
            frac_len = min_frac;
        }
        if trailing_zero == 1 && frac_buf[..frac_len].iter().all(|&b| b == b'0') {
            frac_len = 0;
        }

        let int_len = int_end - int_start;
        if int_len < min_int {
            let pad = min_int - int_len;
            int_start -= pad;
            int_buf[int_start..int_start + pad].fill(b'0');
        }

        let int_digits = &int_buf[int_start..int_end];
        let frac_digits = &frac_buf[..frac_len];
        let is_zero =
            int_digits.iter().all(|&b| b == b'0') && frac_digits.iter().all(|&b| b == b'0');
        let sign = self.compute_sign(negative, is_zero, false);
        self.emit_fast_output_into(sign, None, int_digits, frac_digits, out)
    }

    #[inline]
    fn write_mapped_digits(
        &self,
        ascii_digits: &[u8],
        out: &mut StackOut<'_>,
    ) -> Result<(), Error> {
        if self.resolved.numbering_system == "latn" {
            // SAFETY: ascii_digits contains only ASCII '0'..='9'.
            out.push_str(unsafe { std::str::from_utf8_unchecked(ascii_digits) });
            return Ok(());
        }
        let metadata = metadata::load()?;
        if let Some(digits) = metadata.digits.get(&self.resolved.numbering_system) {
            for &b in ascii_digits {
                if let Some(mapped) = digits.get((b - b'0') as usize) {
                    out.push_str(mapped);
                } else {
                    out.push_ascii(b);
                }
            }
        } else {
            // SAFETY: ascii_digits contains only ASCII '0'..='9'.
            out.push_str(unsafe { std::str::from_utf8_unchecked(ascii_digits) });
        }
        Ok(())
    }

    fn write_fast_number_body(
        &self,
        symbols: &crate::data::Symbols,
        special: Option<&'static str>,
        int_digits: &[u8],
        frac_digits: &[u8],
        grouping: [usize; 2],
        out: &mut StackOut<'_>,
    ) -> Result<(), Error> {
        if let Some(special) = special {
            out.push_str(if special == "NaN" {
                &symbols.nan
            } else {
                &symbols.infinity
            });
            return Ok(());
        }
        let [primary, secondary] = grouping;
        if self.grouped(int_digits.len(), primary) {
            if primary == 0 || secondary == 0 {
                return Err(Error::InvalidData("Empty number grouping interval".into()));
            }
            let leading = int_digits.len().saturating_sub(primary);
            let first = if leading == 0 {
                int_digits.len()
            } else {
                1 + (leading - 1) % secondary
            };
            let separator = if self.resolved.style == "currency" {
                symbols.currency_group.as_ref().unwrap_or(&symbols.group)
            } else {
                &symbols.group
            };
            let mut start = 0;
            let mut end = first;
            while start < int_digits.len() {
                if start != 0 {
                    out.push_str(separator);
                }
                self.write_mapped_digits(&int_digits[start..end], out)?;
                start = end;
                let remaining = int_digits.len() - start;
                end += if remaining > primary {
                    secondary
                } else {
                    remaining
                };
            }
        } else {
            self.write_mapped_digits(int_digits, out)?;
        }
        if !frac_digits.is_empty() {
            let separator = if self.resolved.style == "currency" {
                symbols
                    .currency_decimal
                    .as_ref()
                    .unwrap_or(&symbols.decimal)
            } else {
                &symbols.decimal
            };
            out.push_str(separator);
            self.write_mapped_digits(frac_digits, out)?;
        }
        Ok(())
    }

    fn emit_fast_output_into(
        &self,
        sign: i8,
        special: Option<&'static str>,
        int_digits: &[u8],
        frac_digits: &[u8],
        out: &mut StackOut<'_>,
    ) -> Result<(), Error> {
        let symbols = &self.data.numbers.symbols[&self.system];
        if self.standard_simple_decimal {
            if sign < 0 {
                out.push_str(&symbols.minus_sign);
            } else if sign > 0 {
                out.push_str(&symbols.plus_sign);
            }
            return self.write_fast_number_body(
                symbols,
                special,
                int_digits,
                frac_digits,
                [3, 3],
                out,
            );
        }
        let style = self.style_plan(sign, false)?;
        let (style_plan, style_tokens) = style.parts();
        let token_ids = &style_plan[2..];
        let is_currency = self.resolved.style == "currency";
        let currency_code = self.resolved.currency.as_deref().unwrap_or("");
        let currency_label = if is_currency {
            let currency = self.currency.as_deref();
            match self.resolved.currency_display {
                Some("code") => currency_code,
                Some("symbol") => currency
                    .map(|value| value.symbol.as_str())
                    .unwrap_or(currency_code),
                _ => currency
                    .map(|value| value.narrow.as_str())
                    .unwrap_or(currency_code),
            }
        } else {
            ""
        };
        let spacing = if is_currency && (self.currency_space_before || self.currency_space_after) {
            Some(&self.data.numbers.currency[&self.system].currency_spacing)
        } else {
            None
        };
        let mut inserted_before = false;
        let mut inserted_after = false;
        let mut previous = "";
        for (idx, &id) in token_ids.iter().enumerate() {
            let (kind, value) = &style_tokens[id];
            let preceding = previous;
            previous = kind.as_str();
            match kind.as_str() {
                "number" => {
                    self.write_fast_number_body(
                        symbols,
                        special,
                        int_digits,
                        frac_digits,
                        [style_plan[0], style_plan[1]],
                        out,
                    )?;
                }
                "approximatelySign" => out.push_str(&symbols.approximately_sign),
                "minusSign" => out.push_str(&symbols.minus_sign),
                "plusSign" => out.push_str(&symbols.plus_sign),
                "percentSign" => out.push_str(&symbols.percent_sign),
                "currency" => {
                    if self.currency_space_before && !inserted_before && preceding == "number" {
                        if let Some(spacing) = spacing {
                            out.push_str(&spacing.before_insert_between);
                            inserted_before = true;
                        }
                    }
                    out.push_str(currency_label);
                    let next_is_number = token_ids
                        .get(idx + 1)
                        .is_some_and(|&next_id| style_tokens[next_id].0 == "number");
                    if self.currency_space_after && !inserted_after && next_is_number {
                        if let Some(spacing) = spacing {
                            out.push_str(&spacing.after_insert_between);
                            inserted_after = true;
                        }
                    }
                }
                "compact" | "literal" => out.push_str(value),
                _ => return Err(missing("pattern token")),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_symbol_fast_path_matches_icu() {
        let map = CodePointMapData::<GeneralCategory>::new();
        for b in 0u8..=127u8 {
            let ch = b as char;
            assert_eq!(
                is_unicode_symbol(ch),
                GeneralCategoryGroup::Symbol.contains(map.get(ch)),
                "mismatch for ASCII byte {b} ({ch:?})"
            );
        }
    }
}
