//! ECMA-402 Locale records. ICU4X-backed canonicalization is shared with the
//! canonical-locale crate; preference data uses the TS package's CLDR sources.
//! Observable JS coercion, option access order and brands belong at the boundary.

mod data_generated;
pub mod ffi;
pub mod matcher;

use std::collections::BTreeSet;
use std::fmt;

use formatjs_intl_getcanonicallocales::canonicalize_locale;
use serde::{Deserialize, Serialize};
use tinystr::TinyAsciiStr;

use data_generated::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LocaleError {
    InvalidTag,
    InvalidOption(String),
}

impl fmt::Display for LocaleError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTag => output.write_str("Invalid language tag"),
            Self::InvalidOption(name) => write!(output, "Invalid Intl.Locale option: {name}"),
        }
    }
}

impl std::error::Error for LocaleError {}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LocaleOptions {
    pub language: Option<String>,
    pub script: Option<String>,
    pub region: Option<String>,
    pub variants: Option<String>,
    pub calendar: Option<String>,
    pub collation: Option<String>,
    pub first_day_of_week: Option<String>,
    pub hour_cycle: Option<String>,
    pub case_first: Option<String>,
    pub numeric: Option<bool>,
    pub numbering_system: Option<String>,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct BorrowedLocaleOptions<'a> {
    pub language: Option<&'a str>,
    pub script: Option<&'a str>,
    pub region: Option<&'a str>,
    pub variants: Option<&'a str>,
    pub calendar: Option<&'a str>,
    pub collation: Option<&'a str>,
    pub first_day_of_week: Option<&'a str>,
    pub hour_cycle: Option<&'a str>,
    pub case_first: Option<&'a str>,
    pub numeric: Option<bool>,
    pub numbering_system: Option<&'a str>,
}

impl<'a> BorrowedLocaleOptions<'a> {
    fn is_empty(&self) -> bool {
        self.language.is_none()
            && self.script.is_none()
            && self.region.is_none()
            && self.variants.is_none()
            && self.calendar.is_none()
            && self.collation.is_none()
            && self.first_day_of_week.is_none()
            && self.hour_cycle.is_none()
            && self.case_first.is_none()
            && self.numeric.is_none()
            && self.numbering_system.is_none()
    }

    fn has_lang_override(&self) -> bool {
        self.language.is_some()
            || self.script.is_some()
            || self.region.is_some()
            || self.variants.is_some()
    }

    fn has_unicode_override(&self) -> bool {
        self.numeric.is_some()
            || self.calendar.is_some()
            || self.collation.is_some()
            || self.first_day_of_week.is_some()
            || self.hour_cycle.is_some()
            || self.case_first.is_some()
            || self.numbering_system.is_some()
    }
}

fn ascii_letters(value: &str) -> bool {
    value.as_bytes().iter().all(u8::is_ascii_alphabetic)
}

fn variant(value: &str) -> bool {
    value.as_bytes().iter().all(u8::is_ascii_alphanumeric)
        && ((5..=8).contains(&value.len())
            || (value.len() == 4 && value.as_bytes()[0].is_ascii_digit()))
}

fn validate_variants(value: &str) -> bool {
    let mut seen_stack = [""; 8];
    let mut stack_len = 0usize;
    let mut seen_heap: Option<Vec<&str>> = None;
    for part in value.split('-') {
        if !variant(part) {
            return false;
        }
        if let Some(ref mut heap) = seen_heap {
            if heap.iter().any(|prev| prev.eq_ignore_ascii_case(part)) {
                return false;
            }
            heap.push(part);
        } else {
            if seen_stack[..stack_len]
                .iter()
                .any(|prev| prev.eq_ignore_ascii_case(part))
            {
                return false;
            }
            if stack_len < seen_stack.len() {
                seen_stack[stack_len] = part;
                stack_len += 1;
            } else {
                let mut heap = Vec::with_capacity(16);
                heap.extend_from_slice(&seen_stack);
                heap.push(part);
                seen_heap = Some(heap);
            }
        }
    }
    true
}

fn unicode_type(value: &str) -> bool {
    value.split('-').all(|part| {
        (3..=8).contains(&part.len()) && part.as_bytes().iter().all(u8::is_ascii_alphanumeric)
    })
}

fn weekday(value: &str) -> &str {
    // WeekdayToUValue 1–2 / Table 26: only exact numeric strings are mapped.
    // https://tc39.es/ecma402/#sec-weekdaytouvalue
    match value {
        "0" | "7" => "sun",
        "1" => "mon",
        "2" => "tue",
        "3" => "wed",
        "4" => "thu",
        "5" => "fri",
        "6" => "sat",
        _ => value,
    }
}

/// Validate immediately after each JS GetOption, before reading later options.
pub fn validate_option(name: &str, value: &str) -> Result<(), LocaleError> {
    // UpdateLanguageId 1–9 and Intl.Locale 16–35 validate syntax/allowed values.
    // https://tc39.es/ecma402/#sec-updatelanguageid
    // https://tc39.es/ecma402/#sec-Intl.Locale
    let valid = match name {
        "language" => {
            ((2..=3).contains(&value.len()) || (5..=8).contains(&value.len()))
                && ascii_letters(value)
        }
        "script" => value.len() == 4 && ascii_letters(value),
        "region" => {
            (value.len() == 2 && ascii_letters(value))
                || (value.len() == 3 && value.as_bytes().iter().all(u8::is_ascii_digit))
        }
        "variants" => validate_variants(value),
        "calendar" | "collation" | "numberingSystem" => unicode_type(value),
        "firstDayOfWeek" => unicode_type(weekday(value)),
        "hourCycle" => matches!(value, "h11" | "h12" | "h23" | "h24"),
        "caseFirst" => matches!(value, "upper" | "lower" | "false"),
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(LocaleError::InvalidOption(name.to_owned()))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Lsr {
    language: TinyAsciiStr<8>,
    script: Option<TinyAsciiStr<4>>,
    region: Option<TinyAsciiStr<3>>,
}

// Canonical grammar and validated overrides bound every ASCII subtag.
fn subtag<const N: usize>(value: &str) -> TinyAsciiStr<N> {
    TinyAsciiStr::try_from_str(value).expect("validated locale subtag")
}

impl Lsr {
    fn parse(tag: &str) -> Self {
        let mut parts = tag.split('-').peekable();
        let language = subtag(parts.next().expect("validated language subtag"));
        let script = parts
            .next_if(|part| part.len() == 4 && ascii_letters(part))
            .map(subtag);
        let region = parts
            .next_if(|part| {
                part.len() == 2
                    || (part.len() == 3 && part.as_bytes().iter().all(u8::is_ascii_digit))
            })
            .map(subtag);
        Self {
            language,
            script,
            region,
        }
    }

    fn emitted_len(&self) -> usize {
        self.language.len()
            + self.script.map_or(0, |s| 1 + s.len())
            + self.region.map_or(0, |r| 1 + r.len())
    }

    fn push_to(&self, out: &mut String) {
        out.push_str(self.language.as_str());
        if let Some(script) = self.script {
            out.push('-');
            out.push_str(script.as_str());
        }
        if let Some(region) = self.region {
            out.push('-');
            out.push_str(region.as_str());
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct KeywordSpan {
    key: [u8; 2],
    start: u32,
    end: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Locale {
    tag: String,
    lsr: Lsr,
    base_name_end: usize,
    variants_start: usize,
    keywords: Vec<KeywordSpan>,
}

impl fmt::Display for Locale {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(&self.tag)
    }
}

fn lookup(table: &PackedStrMap, key: &str) -> Option<&'static str> {
    let entries = table.entries;
    let count = entries.len().checked_sub(1)?;
    let bytes = table.bytes;
    let mut lo = 0usize;
    let mut hi = count;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let entry = entries[mid];
        let start = (entry & 0x03FF_FFFF) as usize;
        let key_len = (entry >> 26) as usize;
        let candidate = &bytes[start..start + key_len];
        match candidate.cmp(key) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => {
                let end = (entries[mid + 1] & 0x03FF_FFFF) as usize;
                return Some(&bytes[start + key_len..end]);
            }
        }
    }
    None
}

fn lookup_week(table: &PackedWeekData, key: &str) -> Option<(u8, &'static [u8])> {
    let entries = table.entries;
    let count = entries.len().checked_sub(1)?;
    let bytes = table.bytes;
    let key_bytes = key.as_bytes();
    let mut lo = 0usize;
    let mut hi = count;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let entry = entries[mid];
        let start = (entry & 0x03FF_FFFF) as usize;
        let key_len = (entry >> 26) as usize;
        let candidate = &bytes[start..start + key_len];
        match candidate.cmp(key_bytes) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => {
                let end = (entries[mid + 1] & 0x03FF_FFFF) as usize;
                let first_day = bytes[start + key_len];
                let weekend = &bytes[start + key_len + 1..end];
                return Some((first_day, weekend));
            }
        }
    }
    None
}

fn lookup_likely(
    language: TinyAsciiStr<8>,
    script: Option<TinyAsciiStr<4>>,
    region: Option<TinyAsciiStr<3>>,
) -> Option<&'static str> {
    let mut buf = [0u8; 17];
    let lb = language.as_bytes();
    buf[..lb.len()].copy_from_slice(lb);
    let mut len = lb.len();
    if let Some(s) = script {
        buf[len] = b'-';
        len += 1;
        let sb = s.as_bytes();
        buf[len..len + sb.len()].copy_from_slice(sb);
        len += sb.len();
    }
    if let Some(r) = region {
        buf[len] = b'-';
        len += 1;
        let rb = r.as_bytes();
        buf[len..len + rb.len()].copy_from_slice(rb);
        len += rb.len();
    }
    let key = std::str::from_utf8(&buf[..len]).expect("ASCII subtags");
    lookup(&LIKELY_SUBTAGS, key)
}

fn lookup_lang_region(
    table: &PackedStrMap,
    language: TinyAsciiStr<8>,
    region: TinyAsciiStr<3>,
) -> Option<&'static str> {
    let mut buf = [0u8; 12];
    let lb = language.as_bytes();
    let rb = region.as_bytes();
    buf[..lb.len()].copy_from_slice(lb);
    buf[lb.len()] = b'-';
    buf[lb.len() + 1..lb.len() + 1 + rb.len()].copy_from_slice(rb);
    let key = std::str::from_utf8(&buf[..lb.len() + 1 + rb.len()]).expect("ASCII subtags");
    lookup(table, key)
}

fn is_canonical_cldr_calendar(value: &str) -> bool {
    matches!(
        value,
        "gregory"
            | "islamic-umalqura"
            | "islamic"
            | "islamic-civil"
            | "islamic-tbla"
            | "persian"
            | "chinese"
            | "coptic"
            | "ethiopic"
            | "hebrew"
            | "indian"
            | "japanese"
            | "dangi"
            | "islamic-rgsa"
            | "buddhist"
            | "roc"
    )
}

fn find_next_singleton(bytes: &[u8], from: usize) -> Option<usize> {
    let len = bytes.len();
    let mut i = from;
    while i + 2 < len {
        if bytes[i] == b'-' && bytes[i + 2] == b'-' {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn push_ascii_lowercase(out: &mut String, value: &str) {
    if value.as_bytes().iter().all(|b| !b.is_ascii_uppercase()) {
        out.push_str(value);
    } else {
        for b in value.bytes() {
            out.push(b.to_ascii_lowercase() as char);
        }
    }
}

impl Locale {
    pub(crate) fn from_tag(tag: &str) -> Result<Self, LocaleError> {
        canonicalize_locale(tag)
            .map(Self::parse)
            .map_err(|_| LocaleError::InvalidTag)
    }

    pub fn new(tag: &str, options: &LocaleOptions) -> Result<Self, LocaleError> {
        let borrowed = BorrowedLocaleOptions {
            language: options.language.as_deref(),
            script: options.script.as_deref(),
            region: options.region.as_deref(),
            variants: options.variants.as_deref(),
            calendar: options.calendar.as_deref(),
            collation: options.collation.as_deref(),
            first_day_of_week: options.first_day_of_week.as_deref(),
            hour_cycle: options.hour_cycle.as_deref(),
            case_first: options.case_first.as_deref(),
            numeric: options.numeric,
            numbering_system: options.numbering_system.as_deref(),
        };
        Self::from_tag_and_options(tag, &borrowed)
    }

    pub(crate) fn from_tag_and_options(
        tag: &str,
        options: &BorrowedLocaleOptions<'_>,
    ) -> Result<Self, LocaleError> {
        // Intl.Locale 11–14: validate and canonicalize the original tag before
        // overrides, so alias resolution keeps its original language context.
        // https://tc39.es/ecma402/#sec-Intl.Locale
        let mut locale = Self::from_tag(tag)?;
        if options.is_empty() {
            return Ok(locale);
        }
        for (name, value) in [
            ("language", options.language),
            ("script", options.script),
            ("region", options.region),
            ("variants", options.variants),
            ("calendar", options.calendar),
            ("collation", options.collation),
            ("firstDayOfWeek", options.first_day_of_week),
            ("hourCycle", options.hour_cycle),
            ("caseFirst", options.case_first),
            ("numberingSystem", options.numbering_system),
        ] {
            if let Some(value) = value {
                validate_option(name, value)?;
            }
        }
        // UpdateLanguageId 10–14 canonicalizes overrides before Unicode options;
        // an unchanged language ID is already canonical.
        // https://tc39.es/ecma402/#sec-updatelanguageid
        if options.has_lang_override() {
            let new_lsr = Lsr {
                language: options.language.map(subtag).unwrap_or(locale.lsr.language),
                script: options.script.map(subtag).or(locale.lsr.script),
                region: options.region.map(subtag).or(locale.lsr.region),
            };
            let variants = options.variants.or_else(|| locale.variants_str());
            let ext = &locale.tag[locale.base_name_end..];
            let mut candidate = String::with_capacity(
                new_lsr.emitted_len() + variants.map_or(0, |v| 1 + v.len()) + ext.len(),
            );
            new_lsr.push_to(&mut candidate);
            if let Some(v) = variants {
                candidate.push('-');
                candidate.push_str(v);
            }
            candidate.push_str(ext);
            locale =
                Self::parse(canonicalize_locale(&candidate).map_err(|_| LocaleError::InvalidTag)?);
        }
        // Without Unicode overrides, the parsed extensions are already canonical.
        if !options.has_unicode_override() {
            return Ok(locale);
        }
        let mut overrides = [([0u8; 2], ""); 7];
        let mut override_len = 0usize;
        let numeric = options.numeric.map(|v| if v { "true" } else { "false" });
        let first_day = options.first_day_of_week.map(weekday);
        for (key, value) in [
            (*b"ca", options.calendar),
            (*b"co", options.collation),
            (*b"fw", first_day),
            (*b"hc", options.hour_cycle),
            (*b"kf", options.case_first),
            (*b"kn", numeric),
            (*b"nu", options.numbering_system),
        ] {
            if let Some(value) = value {
                overrides[override_len] = (key, value);
                override_len += 1;
            }
        }
        // MakeLocaleRecord 4.e–f canonicalizes option values and stores exactly
        // the canonical keywords serialized in [[Locale]], including empty kn.
        // https://tc39.es/ecma402/#sec-makelocalerecord
        // ECMA-402 §§9.2.2 and 9.2.6 canonicalize the rewritten extension.
        // https://tc39.es/ecma402/#sec-canonicalizeuvalue
        // https://tc39.es/ecma402/#sec-insert-unicode-extension-and-canonicalize
        let candidate = locale.emit_with_unicode_overrides(&overrides[..override_len]);
        Ok(Self::parse(
            canonicalize_locale(&candidate).map_err(|_| LocaleError::InvalidTag)?,
        ))
    }

    fn parse(tag: String) -> Self {
        let bytes = tag.as_bytes();
        let len = bytes.len();
        let mut pos = 0usize;
        while pos < len && bytes[pos] != b'-' {
            pos += 1;
        }
        let language = subtag(&tag[..pos]);
        let mut script = None;
        let mut region = None;
        let mut variants_start = usize::MAX;
        let mut base_name_end = len;

        while pos < len {
            let seg_start = pos + 1;
            let mut seg_end = seg_start;
            while seg_end < len && bytes[seg_end] != b'-' {
                seg_end += 1;
            }
            let seg_len = seg_end - seg_start;
            if seg_len == 1 {
                base_name_end = pos;
                break;
            }
            if variants_start == usize::MAX {
                let seg = &tag[seg_start..seg_end];
                if script.is_none() && region.is_none() && seg_len == 4 && ascii_letters(seg) {
                    script = Some(subtag(seg));
                } else if region.is_none()
                    && (seg_len == 2
                        || (seg_len == 3
                            && bytes[seg_start..seg_end].iter().all(u8::is_ascii_digit)))
                {
                    region = Some(subtag(seg));
                } else {
                    variants_start = seg_start;
                }
            }
            pos = seg_end;
        }
        if variants_start == usize::MAX {
            variants_start = base_name_end;
        }

        let mut keywords = Vec::new();
        if base_name_end < len {
            let eb = &bytes[base_name_end..];
            let elen = eb.len();
            let mut i = 0usize;
            while i + 2 < elen {
                let singleton = eb[i + 1];
                if singleton == b'x' {
                    break;
                }
                if singleton == b'u' {
                    // ECMA-402 §9.2.5 collects Unicode extension keyword/value components.
                    // https://tc39.es/ecma402/#sec-unicode-extension-components
                    let mut j = i + 3;
                    while j < elen {
                        let s_start = j;
                        while j < elen && eb[j] != b'-' {
                            j += 1;
                        }
                        let s_end = j;
                        let s_len = s_end - s_start;
                        if s_len == 1 {
                            break;
                        }
                        if s_len == 2 {
                            let key = [eb[s_start], eb[s_start + 1]];
                            let val_start = if j < elen { j + 1 } else { j };
                            let mut val_end = s_end;
                            while j < elen {
                                let n_start = j + 1;
                                let mut n_end = n_start;
                                while n_end < elen && eb[n_end] != b'-' {
                                    n_end += 1;
                                }
                                if n_end - n_start >= 3 {
                                    val_end = n_end;
                                    j = n_end;
                                } else {
                                    break;
                                }
                            }
                            let start = if val_end > s_end { val_start } else { s_end };
                            keywords.push(KeywordSpan {
                                key,
                                start: start as u32,
                                end: val_end as u32,
                            });
                        }
                        if j < elen {
                            j += 1;
                        }
                    }
                    break;
                }
                match find_next_singleton(eb, i + 3) {
                    Some(next) => i = next,
                    None => break,
                }
            }
        }

        Self {
            tag,
            lsr: Lsr {
                language,
                script,
                region,
            },
            base_name_end,
            variants_start,
            keywords,
        }
    }

    fn emit_with_unicode_overrides(&self, overrides: &[([u8; 2], &str)]) -> String {
        let base = &self.tag[..self.base_name_end];
        let ext = &self.tag[self.base_name_end..];
        let eb = ext.as_bytes();
        let elen = eb.len();

        let mut u_insert = elen;
        let mut u_body: Option<&str> = None;
        let mut after_u = elen;

        let mut i = 0usize;
        while i + 2 < elen {
            let singleton = eb[i + 1];
            if singleton == b'x' || singleton > b'u' {
                u_insert = i;
                after_u = i;
                break;
            }
            let next = find_next_singleton(eb, i + 3).unwrap_or(elen);
            if singleton == b'u' {
                u_insert = i;
                u_body = Some(&ext[i + 3..next]);
                after_u = next;
                break;
            }
            i = next;
        }

        let extra: usize = overrides.iter().map(|(_, v)| 4 + v.len()).sum();
        let mut out = String::with_capacity(self.tag.len() + 3 + extra);
        out.push_str(base);
        out.push_str(&ext[..u_insert]);
        out.push_str("-u");

        if let Some(body) = u_body {
            // Preserve leading Unicode attributes (subtags of length >= 3 before first 2-byte key).
            let bb = body.as_bytes();
            let mut attr_end = 0usize;
            let mut p = 0usize;
            while p < bb.len() {
                let s_start = p;
                while p < bb.len() && bb[p] != b'-' {
                    p += 1;
                }
                if p - s_start < 3 {
                    break;
                }
                attr_end = p;
                if p < bb.len() {
                    p += 1;
                }
            }
            if attr_end > 0 {
                out.push('-');
                out.push_str(&body[..attr_end]);
            }
        }

        let mut ki = 0usize;
        let mut oi = 0usize;
        while ki < self.keywords.len() || oi < overrides.len() {
            if oi < overrides.len()
                && (ki == self.keywords.len() || overrides[oi].0 <= self.keywords[ki].key)
            {
                let (key, value) = overrides[oi];
                if ki < self.keywords.len() && self.keywords[ki].key == key {
                    ki += 1;
                }
                oi += 1;
                out.push('-');
                out.push(key[0] as char);
                out.push(key[1] as char);
                if !value.is_empty() {
                    out.push('-');
                    push_ascii_lowercase(&mut out, value);
                }
            } else {
                let span = self.keywords[ki];
                ki += 1;
                out.push('-');
                out.push(span.key[0] as char);
                out.push(span.key[1] as char);
                if span.start < span.end {
                    out.push('-');
                    out.push_str(&ext[span.start as usize..span.end as usize]);
                }
            }
        }

        out.push_str(&ext[after_u..]);
        out
    }

    fn with_lsr(&self, lsr: Lsr) -> Self {
        if lsr == self.lsr {
            return self.clone();
        }
        // Existing variants and extensions are canonical; only language/script/region change.
        let variants = self.variants_str();
        let ext = &self.tag[self.base_name_end..];
        let lsr_len = lsr.emitted_len();
        let base_name_end = lsr_len + variants.map_or(0, |v| 1 + v.len());
        let variants_start = if variants.is_some() {
            lsr_len + 1
        } else {
            base_name_end
        };
        let mut tag = String::with_capacity(base_name_end + ext.len());
        lsr.push_to(&mut tag);
        if let Some(v) = variants {
            tag.push('-');
            tag.push_str(v);
        }
        tag.push_str(ext);
        Self {
            tag,
            lsr,
            base_name_end,
            variants_start,
            keywords: self.keywords.clone(),
        }
    }

    pub(crate) fn write_with_lsr(&self, lsr: Lsr, out: &mut Vec<u8>) {
        if lsr == self.lsr {
            out.extend_from_slice(self.tag.as_bytes());
            return;
        }
        out.extend_from_slice(lsr.language.as_bytes());
        if let Some(script) = lsr.script {
            out.push(b'-');
            out.extend_from_slice(script.as_bytes());
        }
        if let Some(region) = lsr.region {
            out.push(b'-');
            out.extend_from_slice(region.as_bytes());
        }
        if let Some(v) = self.variants_str() {
            out.push(b'-');
            out.extend_from_slice(v.as_bytes());
        }
        out.extend_from_slice(self.tag[self.base_name_end..].as_bytes());
    }

    pub fn as_str(&self) -> &str {
        &self.tag
    }
    // ECMA-402 §15.5.1 returns the language identifier without extensions.
    // https://tc39.es/ecma402/#sec-getlocalebasename
    pub fn base_name(&self) -> String {
        self.base_name_str().to_owned()
    }
    pub fn base_name_str(&self) -> &str {
        &self.tag[..self.base_name_end]
    }
    // ECMA-402 §15.5.2 https://tc39.es/ecma402/#sec-getlocalelanguage
    pub fn language(&self) -> &str {
        &self.lsr.language
    }
    // ECMA-402 §15.5.3 https://tc39.es/ecma402/#sec-getlocalescript
    pub fn script(&self) -> Option<&str> {
        self.lsr.script.as_deref()
    }
    // ECMA-402 §15.5.4 https://tc39.es/ecma402/#sec-getlocaleregion
    pub fn region(&self) -> Option<&str> {
        self.lsr.region.as_deref()
    }
    // ECMA-402 §15.5.5 joins variants when present.
    // https://tc39.es/ecma402/#sec-getlocalevariants
    pub fn variants(&self) -> Option<String> {
        self.variants_str().map(str::to_owned)
    }
    pub fn variants_str(&self) -> Option<&str> {
        (self.variants_start < self.base_name_end)
            .then(|| &self.tag[self.variants_start..self.base_name_end])
    }
    // ECMA-402 §15.5.6 looks up a keyword in the parsed Unicode extension.
    // https://tc39.es/ecma402/#sec-unicodeextensionvalue
    pub fn keyword(&self, key: &str) -> Option<&str> {
        let kb: [u8; 2] = key.as_bytes().try_into().ok()?;
        let ext = &self.tag[self.base_name_end..];
        for span in &self.keywords {
            if span.key == kb {
                return Some(&ext[span.start as usize..span.end as usize]);
            }
            if span.key > kb {
                break;
            }
        }
        None
    }
    pub fn numeric(&self) -> bool {
        matches!(self.keyword("kn"), Some("" | "true"))
    }

    pub(crate) fn maximized_lsr(lsr: Lsr) -> Lsr {
        // UTS 35 Add Likely Subtags 1.2–3: discard unknown script/region only
        // for matching; keep supplied fields and report a genuine no-match.
        // https://github.com/unicode-org/cldr/blob/acd6d88ae493633240e19a87a721076a8a75c310/docs/ldml/tr35.md#L2542-L2556
        let script = lsr.script.filter(|value| value.as_str() != "Zzzz");
        let region = lsr.region.filter(|value| value.as_str() != "ZZ");
        if lsr.language != "und" && script.is_some() && region.is_some() {
            return lsr;
        }
        let found = if script.is_some() && region.is_some() {
            lookup_likely(lsr.language, script, region)
                .or_else(|| lookup_likely(lsr.language, script, None))
                .or_else(|| lookup_likely(lsr.language, None, region))
                .or_else(|| lookup_likely(lsr.language, None, None))
        } else if script.is_some() {
            lookup_likely(lsr.language, script, None)
                .or_else(|| lookup_likely(lsr.language, None, None))
        } else if region.is_some() {
            lookup_likely(lsr.language, None, region)
                .or_else(|| lookup_likely(lsr.language, None, None))
        } else {
            lookup_likely(lsr.language, None, None)
        };
        if let Some(found) = found {
            let replacement = Lsr::parse(found);
            return Lsr {
                language: if lsr.language == "und" {
                    replacement.language
                } else {
                    lsr.language
                },
                script: script.or(replacement.script),
                region: region.or(replacement.region),
            };
        }
        lsr
    }

    pub(crate) fn minimized_lsr(lsr: Lsr) -> Lsr {
        // Remove Likely Subtags 1–6: compare maximized trials in language,
        // language-region, language-script order, keeping variants/extensions.
        // https://github.com/unicode-org/cldr/blob/acd6d88ae493633240e19a87a721076a8a75c310/docs/ldml/tr35.md#L2595-L2601
        let maximal = Self::maximized_lsr(lsr);
        for (script, region) in [(None, None), (None, maximal.region), (maximal.script, None)] {
            let trial = Lsr {
                language: maximal.language,
                script,
                region,
            };
            if Self::maximized_lsr(trial) == maximal {
                return trial;
            }
        }
        maximal
    }

    pub fn maximize(&self) -> Self {
        // Intl.Locale.prototype.maximize 3–4 preserves variants/extensions.
        // https://tc39.es/ecma402/#sec-Intl.Locale.prototype.maximize
        self.with_lsr(Self::maximized_lsr(self.lsr))
    }

    pub fn minimize(&self) -> Self {
        self.with_lsr(Self::minimized_lsr(self.lsr))
    }

    // ECMA-402 §15.5.6–7 validates the keyword and canonicalizes its region.
    // https://tc39.es/ecma402/#sec-canonicalunicodesubdivision
    fn subdivision_region(&self, key: &str) -> Option<TinyAsciiStr<3>> {
        let value = self.keyword(key)?;
        let size = if value.len() >= 3 && value.as_bytes()[..2].iter().all(u8::is_ascii_alphabetic)
        {
            2
        } else if value.len() >= 4 && value.as_bytes()[..3].iter().all(u8::is_ascii_digit) {
            3
        } else {
            return None;
        };
        if !(1..=4).contains(&(value.len() - size))
            || !value.as_bytes()[size..]
                .iter()
                .all(u8::is_ascii_alphanumeric)
        {
            return None;
        }
        let mut buf = [0u8; 7];
        buf[..4].copy_from_slice(b"und-");
        buf[4..4 + size].copy_from_slice(&value.as_bytes()[..size]);
        let probe = std::str::from_utf8(&buf[..4 + size]).ok()?;
        let canon = canonicalize_locale(probe).ok()?;
        Lsr::parse(&canon).region
    }

    fn region_preference(&self) -> (TinyAsciiStr<3>, Option<TinyAsciiStr<3>>) {
        // RegionPreference 1–4: explicit region, subdivision, likely region,
        // then world; the rg override is separate and only used with data.
        // https://tc39.es/ecma402/#sec-regionpreference
        let region = self
            .lsr
            .region
            .or_else(|| self.subdivision_region("sd"))
            .or_else(|| Self::maximized_lsr(self.lsr).region)
            .unwrap_or_else(|| subtag("001"));
        (region, self.subdivision_region("rg"))
    }

    pub fn calendars(&self) -> Vec<String> {
        self.calendars_with_support(None)
    }

    // ECMA-402 §15.2.2: locale-specific calendar data and calendar availability.
    // https://tc39.es/ecma402/#sec-intl.locale-internal-slots
    pub fn calendars_with_support(&self, available: Option<&[String]>) -> Vec<String> {
        if let Some(value) = self.keyword("ca") {
            return vec![value.to_owned()];
        }
        let (region, region_override) = self.region_preference();
        // CalendarsOfLocale steps 2–6 select the preferred region's data.
        // https://tc39.es/ecma402/#sec-calendarsoflocale
        for candidate in region_override.iter().chain(std::iter::once(&region)) {
            if let Some(values) = lookup_lang_region(&CALENDARS, self.lsr.language, *candidate)
                .or_else(|| lookup(&CALENDARS, candidate.as_str()))
            {
                // Steps 7–11 canonicalize, filter and deduplicate in preference order.
                let mut result = Vec::new();
                for value in values.split('\0').filter(|v| !v.is_empty()) {
                    let value = if value == "gregorian" {
                        "gregory"
                    } else {
                        value
                    };
                    if is_canonical_cldr_calendar(value) {
                        if available.is_none_or(|vals| vals.iter().any(|v| v == value))
                            && !result.iter().any(|v| v == value)
                        {
                            result.push(value.to_owned());
                        }
                        continue;
                    }
                    let Ok(canon) = canonicalize_locale(&format!("und-u-ca-{value}")) else {
                        continue;
                    };
                    if let Some(calendar) = canon.strip_prefix("und-u-ca-")
                        && !calendar.is_empty()
                        && available.is_none_or(|vals| vals.iter().any(|v| v == calendar))
                        && !result.iter().any(|v| v == calendar)
                    {
                        result.push(calendar.to_owned());
                    }
                }
                if !result.is_empty() {
                    return result;
                }
                break;
            }
        }
        vec!["gregory".to_owned()]
    }

    pub(crate) fn hour_cycles_packed(&self) -> Result<&str, &'static str> {
        if let Some(value) = self.keyword("hc") {
            return Ok(value);
        }
        let (region, region_override) = self.region_preference();
        // HourCyclesOfLocale 2–7 uses the same region preference/data order.
        // https://tc39.es/ecma402/#sec-hourcyclesoflocale
        for candidate in region_override.iter().chain(std::iter::once(&region)) {
            if let Some(values) = lookup_lang_region(&HOUR_CYCLES, self.lsr.language, *candidate)
                .or_else(|| lookup(&HOUR_CYCLES, candidate.as_str()))
            {
                return Err(values);
            }
        }
        Err("h23")
    }

    pub fn hour_cycles(&self) -> Vec<String> {
        match self.hour_cycles_packed() {
            Ok(value) => vec![value.to_owned()],
            Err(values) => values
                .split('\0')
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
                .collect(),
        }
    }

    pub fn numbering_systems(&self, matched_default: Option<&str>) -> Vec<String> {
        // NumberingSystemsOfLocale 1–5: explicit nu, matched formatter default,
        // then latn. The embedding supplies its actual NumberFormat match.
        // https://tc39.es/ecma402/#sec-numberingsystemsoflocale
        self.numbering_systems_with(|| matched_default.map(str::to_owned))
    }

    pub fn numbering_systems_with(
        &self,
        matched_default: impl FnOnce() -> Option<String>,
    ) -> Vec<String> {
        vec![
            self.keyword("nu")
                .map(str::to_owned)
                .or_else(matched_default)
                .unwrap_or_else(|| "latn".to_owned()),
        ]
    }

    /// CLDR metadata default for embeddings using the complete FormatJS data.
    pub fn cldr_default_numbering_system(&self) -> Option<&'static str> {
        let mut candidate = self.base_name_str();
        loop {
            if let Some(values) = lookup(&NUMBERING_SYSTEMS, candidate) {
                return values.split('\0').next().filter(|v| !v.is_empty());
            }
            let end = candidate.rfind('-')?;
            candidate = &candidate[..end];
        }
    }

    pub fn collations(
        &self,
        global: &[String],
        matched: bool,
        mut supported: impl FnMut(&str) -> bool,
    ) -> Vec<String> {
        if let Some(value) = self.keyword("co") {
            return vec![value.to_owned()];
        }
        // CollationsOfLocale 1–5: requested restriction, lookup match or the
        // prescribed emoji/eor fallback, then a fresh sorted unique list.
        // https://tc39.es/ecma402/#sec-collationsoflocale
        if !matched {
            return vec!["emoji".to_owned(), "eor".to_owned()];
        }
        global
            .iter()
            .filter(|value| !["standard", "search"].contains(&value.as_str()) && supported(value))
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    pub(crate) fn time_zones_packed(&self) -> Option<&'static str> {
        // TimeZonesOfLocale 1–4: only an explicit region supplies time zones.
        // https://tc39.es/ecma402/#sec-timezonesoflocale
        let region = self.lsr.region?;
        let mut buf = [0u8; 3];
        let rb = region.as_bytes();
        for (dst, &src) in buf.iter_mut().zip(rb.iter()) {
            *dst = src.to_ascii_lowercase();
        }
        let lower = std::str::from_utf8(&buf[..rb.len()]).expect("ASCII region");
        Some(lookup(&TIME_ZONES, lower).unwrap_or(""))
    }

    pub fn time_zones(&self) -> Option<Vec<String>> {
        let raw = self.time_zones_packed()?;
        Some(
            raw.split('\0')
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
                .collect(),
        )
    }

    pub(crate) fn text_direction(&self) -> Option<&'static str> {
        // TextDirectionOfLocale 1–6: script metadata, independent of extensions;
        // no known/likely script or unknown direction produces undefined.
        // https://tc39.es/ecma402/#sec-textdirectionoflocale
        let script = self
            .lsr
            .script
            .or_else(|| Self::maximized_lsr(self.lsr).script);
        script
            .as_deref()
            .and_then(|script| lookup(&SCRIPT_DIRECTIONS, script))
    }

    pub fn text_info(&self) -> TextInfo {
        TextInfo {
            direction: self.text_direction().map(str::to_owned),
        }
    }

    pub(crate) fn week_info_raw(&self) -> (u8, &'static [u8]) {
        let (region, region_override) = self.region_preference();
        // WeekInfoOfLocale 1–9: available override, region, world, then fw.
        // https://tc39.es/ecma402/#sec-weekinfooflocale
        let fallback = (1u8, &[6u8, 7u8][..]);
        let override_week = region_override
            .as_deref()
            .and_then(|region| lookup_week(&WEEK_DATA, region));
        // The ISO 8601 calendar starts weeks on Monday, unless `rg` selects a region.
        // https://unicode.org/reports/tr35/tr35-dates.html#first-day-overrides
        let calendar_day =
            (override_week.is_none() && self.keyword("ca") == Some("iso8601")).then_some(1);
        let (first_day, weekend) = override_week
            .or_else(|| lookup_week(&WEEK_DATA, region.as_str()))
            .or_else(|| lookup_week(&WEEK_DATA, "001"))
            .unwrap_or(fallback);
        // ECMA-402 §15.5.16 uses one-based weekdays, Monday first.
        // https://tc39.es/ecma402/#sec-weekdayuvaluetonumber
        let day = self.keyword("fw").and_then(|value| match value {
            "mon" => Some(1),
            "tue" => Some(2),
            "wed" => Some(3),
            "thu" => Some(4),
            "fri" => Some(5),
            "sat" => Some(6),
            "sun" => Some(7),
            _ => None,
        });
        (day.or(calendar_day).unwrap_or(first_day), weekend)
    }

    pub fn week_info(&self) -> WeekInfo {
        let (first_day, weekend) = self.week_info_raw();
        WeekInfo {
            first_day,
            weekend: weekend.to_vec(),
        }
    }

    pub fn snapshot(&self, matched_numbering_system: Option<&str>) -> LocaleSnapshot {
        LocaleSnapshot {
            locale: self.tag.clone(),
            base_name: self.base_name(),
            language: self.lsr.language.to_string(),
            script: self.lsr.script.map(|value| value.to_string()),
            region: self.lsr.region.map(|value| value.to_string()),
            variants: self.variants(),
            calendar: self.keyword("ca").map(str::to_owned),
            collation: self.keyword("co").map(str::to_owned),
            hour_cycle: self.keyword("hc").map(str::to_owned),
            case_first: self.keyword("kf").map(str::to_owned),
            numeric: self.numeric(),
            numbering_system: self.keyword("nu").map(str::to_owned),
            first_day_of_week: self.keyword("fw").map(str::to_owned),
            maximized: self.maximize().to_string(),
            minimized: self.minimize().to_string(),
            calendars: self.calendars(),
            hour_cycles: self.hour_cycles(),
            numbering_systems: self.numbering_systems(matched_numbering_system),
            time_zones: self.time_zones(),
            text_info: self.text_info(),
            week_info: self.week_info(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct TextInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeekInfo {
    pub first_day: u8,
    pub weekend: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocaleSnapshot {
    pub locale: String,
    pub base_name: String,
    pub language: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variants: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hour_cycle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case_first: Option<String>,
    pub numeric: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numbering_system: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_day_of_week: Option<String>,
    pub maximized: String,
    pub minimized: String,
    pub calendars: Vec<String>,
    pub hour_cycles: Vec<String>,
    pub numbering_systems: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zones: Option<Vec<String>>,
    pub text_info: TextInfo,
    pub week_info: WeekInfo,
}
