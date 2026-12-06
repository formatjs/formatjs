use crate::{
    Error, Grouping, NumberFormat, Part,
    data::{Compact, Plurals, PreparedPattern, Unit},
    metadata,
    numeric::Numeric,
    options::digit_error,
};
use icu_properties::{
    CodePointMapData,
    props::{GeneralCategory, GeneralCategoryGroup},
};
use std::{borrow::Cow, sync::Arc};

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
        let decimal = self
            .data
            .numbers
            .decimal
            .get(&self.system)
            .ok_or_else(|| missing("decimal"))?;
        Ok(
            if self.resolved.compact_display.as_deref() == Some("long") {
                &decimal.long
            } else {
                &decimal.short
            },
        )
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
        Ok(match self.resolved.notation.as_str() {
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
            .map(String::as_str)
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
        let sign = match self.resolved.sign_display.as_str() {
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
        if matches!(
            self.resolved.notation.as_str(),
            "scientific" | "engineering"
        ) {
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
        let currency = self.data.currencies.get(currency_code);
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
        let symbol = |value: Option<char>| {
            value.is_some_and(|value| {
                GeneralCategoryGroup::Symbol
                    .contains(CodePointMapData::<GeneralCategory>::new().get(value))
            })
        };
        let before = spacing.filter(|spacing| {
            !spacing.before_insert_between.is_empty() && !symbol(currency_label.chars().next())
        });
        let after = spacing.filter(|spacing| {
            !spacing.after_insert_between.is_empty() && !symbol(currency_label.chars().last())
        });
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
            let label = match currency {
                Some(currency) => currency
                    .display_name
                    .get(self.name_category(number)?)
                    .or_else(|| currency.display_name.get("other"))
                    .filter(|name| !name.is_empty())
                    .map(String::as_str)
                    .unwrap_or(currency_code),
                None => currency_code,
            };
            let pattern = &self.data.numbers.currency[&self.system].unit_pattern;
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
            let mut pattern = unit_form(unit, category).cloned();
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
                .or_else(|| unit_form("fallback", category).cloned())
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
}
