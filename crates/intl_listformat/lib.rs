//! ECMA-402 ListFormat with caller-loaded CLDR patterns. Strings are UTF-16
//! code units so host adapters preserve ECMAScript lone surrogates exactly.

use icu_properties::{CodePointMapData, props::Script};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

pub mod ffi;
pub mod registry;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidData(String),
    InvalidOption(&'static str),
    MissingLocale,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Type {
    #[default]
    Conjunction,
    Disjunction,
    Unit,
}
impl Type {
    fn key(self) -> &'static str {
        match self {
            Self::Conjunction => "conjunction",
            Self::Disjunction => "disjunction",
            Self::Unit => "unit",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    #[default]
    Long,
    Short,
    Narrow,
}
impl Style {
    fn key(self) -> &'static str {
        match self {
            Self::Long => "long",
            Self::Short => "short",
            Self::Narrow => "narrow",
        }
    }
}
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Options {
    #[serde(default, rename = "type")]
    pub kind: Type,
    #[serde(default)]
    pub style: Style,
}

enum Token {
    Literal(Vec<u16>, String),
    First,
    Second,
}
enum Context {
    SpanishAnd,
    SpanishOr,
    Hebrew,
}
impl Context {
    fn matches(&self, text: &[u16]) -> bool {
        if text.is_empty() {
            return false;
        }
        let ascii = |index| text.get(index).copied().unwrap_or(0) | 0x20;
        match self {
            Self::SpanishAnd => {
                ascii(0) == b'i' as u16
                    || (ascii(0) == b'h' as u16
                        && ascii(1) == b'i' as u16
                        && (text.len() == 2 || ![b'a' as u16, b'e' as u16].contains(&ascii(2))))
            }
            Self::SpanishOr => {
                [b'o' as u16, b'8' as u16].contains(&ascii(0))
                    || (ascii(0) == b'h' as u16 && ascii(1) == b'o' as u16)
                    || (text.starts_with(&[b'1' as u16, b'1' as u16])
                        && (text.len() == 2 || text[2] == b' ' as u16))
            }
            Self::Hebrew => !char::decode_utf16(text.iter().copied())
                .next()
                .and_then(Result::ok)
                .is_some_and(|character| {
                    CodePointMapData::<Script>::new().get(character) == Script::Hebrew
                }),
        }
    }
    fn matches_str(&self, text: &str) -> bool {
        let bytes = text.as_bytes();
        if bytes.is_empty() {
            return false;
        }
        let ascii = |index| bytes.get(index).copied().unwrap_or(0) | 0x20;
        match self {
            Self::SpanishAnd => {
                ascii(0) == b'i'
                    || (ascii(0) == b'h'
                        && ascii(1) == b'i'
                        && (bytes.len() == 2 || ![b'a', b'e'].contains(&ascii(2))))
            }
            Self::SpanishOr => {
                [b'o', b'8'].contains(&ascii(0))
                    || (ascii(0) == b'h' && ascii(1) == b'o')
                    || (bytes.starts_with(b"11") && (bytes.len() == 2 || bytes[2] == b' '))
            }
            Self::Hebrew => !text.chars().next().is_some_and(|character| {
                CodePointMapData::<Script>::new().get(character) == Script::Hebrew
            }),
        }
    }
}
struct PatternBody {
    tokens: Vec<Token>,
    literal_len: usize,
    literal_utf8_len: usize,
}
struct Pattern {
    body: PatternBody,
    alternate: Option<(Context, PatternBody)>,
}
impl Pattern {
    fn contextual(text: &str, language: &str) -> Result<Self, Error> {
        let mut pattern = Self::parse(text)?;
        // ICU applies these rules only to exact pair/end patterns.
        // https://github.com/unicode-org/icu/blob/release-78.1/icu4c/source/i18n/listformatter.cpp#L124-L211
        let alternate = match (language, text) {
            ("es", "{0} y {1}") => Some((Context::SpanishAnd, "{0} e {1}")),
            ("es", "{0} o {1}") => Some((Context::SpanishOr, "{0} u {1}")),
            ("he" | "iw", "{0} ו{1}") => Some((Context::Hebrew, "{0} ו-{1}")),
            _ => None,
        };
        if let Some((context, text)) = alternate {
            pattern.alternate = Some((context, Self::parse(text)?.body));
        }
        Ok(pattern)
    }
    fn for_next(&self, text: &[u16]) -> &PatternBody {
        match &self.alternate {
            Some((context, body)) if context.matches(text) => body,
            _ => &self.body,
        }
    }
    fn for_next_str(&self, text: &str) -> &PatternBody {
        match &self.alternate {
            Some((context, body)) if context.matches_str(text) => body,
            _ => &self.body,
        }
    }
    fn separator(&self, next: &[u16]) -> Option<&[u16]> {
        match self.for_next(next).tokens.as_slice() {
            [Token::First, Token::Second] => Some(&[]),
            [Token::First, Token::Literal(value, _), Token::Second] => Some(value),
            _ => None,
        }
    }
    fn separator_str(&self, next: &str) -> Option<&str> {
        match self.for_next_str(next).tokens.as_slice() {
            [Token::First, Token::Second] => Some(""),
            [Token::First, Token::Literal(_, value), Token::Second] => Some(value),
            _ => None,
        }
    }
    fn fixed_separator(&self) -> Option<&[u16]> {
        if self.alternate.is_some() {
            return None;
        }
        self.separator(&[])
    }
    fn literal_len(&self, next: &[u16]) -> usize {
        self.for_next(next).literal_len
    }
    fn literal_utf8_len(&self, next: &str) -> usize {
        self.for_next_str(next).literal_utf8_len
    }
    fn parse(text: &str) -> Result<Self, Error> {
        // ECMA-402 §14.2.3 requires each placeholder once. Compile its
        // PartitionPattern result on load; substitution never reparses inputs.
        // https://tc39.es/ecma402/#sec-Intl.ListFormat-internal-slots
        let mut tokens = Vec::new();
        let mut rest = text;
        let mut counts = [0, 0];
        while let Some(open) = rest.find('{') {
            if rest[..open].contains('}') {
                return Err(Error::InvalidData("unmatched pattern brace".into()));
            }
            if open != 0 {
                let lit = &rest[..open];
                tokens.push(Token::Literal(lit.encode_utf16().collect(), lit.to_owned()));
            }
            let (token, index) = if rest[open..].starts_with("{0}") {
                (Token::First, 0)
            } else if rest[open..].starts_with("{1}") {
                (Token::Second, 1)
            } else {
                return Err(Error::InvalidData("invalid pattern placeholder".into()));
            };
            counts[index] += 1;
            tokens.push(token);
            rest = &rest[open + 3..];
        }
        if counts != [1, 1] || rest.contains('}') {
            return Err(Error::InvalidData("pattern needs {0} and {1} once".into()));
        }
        if !rest.is_empty() {
            tokens.push(Token::Literal(
                rest.encode_utf16().collect(),
                rest.to_owned(),
            ));
        }
        let literal_len = tokens
            .iter()
            .map(|token| match token {
                Token::Literal(value, _) => value.len(),
                _ => 0,
            })
            .sum();
        let literal_utf8_len = tokens
            .iter()
            .map(|token| match token {
                Token::Literal(_, value) => value.len(),
                _ => 0,
            })
            .sum();
        Ok(Self {
            body: PatternBody {
                tokens,
                literal_len,
                literal_utf8_len,
            },
            alternate: None,
        })
    }
}
#[derive(Deserialize)]
struct RawTemplates {
    pair: String,
    start: String,
    middle: String,
    end: String,
}
struct Templates {
    pair: Pattern,
    start: Pattern,
    middle: Pattern,
    end: Pattern,
}
impl RawTemplates {
    fn compile(self, language: &str) -> Result<Templates, Error> {
        let raw = self;
        Ok(Templates {
            pair: Pattern::contextual(&raw.pair, language)?,
            start: Pattern::parse(&raw.start)?,
            middle: Pattern::parse(&raw.middle)?,
            end: Pattern::contextual(&raw.end, language)?,
        })
    }
}
pub struct LocalePatterns {
    locale: String,
    aliases: Vec<String>,
    templates: BTreeMap<String, BTreeMap<String, Arc<Templates>>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pack {
    format_version: u8,
    locale: String,
    #[serde(default)]
    aliases: Vec<String>,
    data: BTreeMap<String, BTreeMap<String, RawTemplates>>,
}
impl LocalePatterns {
    pub fn from_json(json: &str) -> Result<Self, Error> {
        let pack: Pack =
            serde_json::from_str(json).map_err(|error| Error::InvalidData(error.to_string()))?;
        Self::from_pack(pack)
    }

    fn from_pack(pack: Pack) -> Result<Self, Error> {
        if pack.format_version != 1 {
            return Err(Error::InvalidData("unsupported pack version".into()));
        }
        let locale = canonical(&pack.locale)?;
        let language = locale.split('-').next().unwrap();
        let mut templates = BTreeMap::new();
        // ECMA-402 §14.2.3 requires all three styles for each list type.
        // https://tc39.es/ecma402/#sec-Intl.ListFormat-internal-slots
        for (kind, styles) in pack.data {
            let mut compiled = BTreeMap::new();
            for (style, raw) in styles {
                compiled.insert(style, Arc::new(raw.compile(language)?));
            }
            for style in ["long", "short", "narrow"] {
                if !compiled.contains_key(style) {
                    return Err(Error::InvalidData(format!("missing {kind}/{style}")));
                }
            }
            templates.insert(kind, compiled);
        }
        for kind in ["conjunction", "disjunction", "unit"] {
            if !templates.contains_key(kind) {
                return Err(Error::InvalidData(format!("missing {kind}")));
            }
        }
        Ok(Self {
            locale,
            aliases: pack
                .aliases
                .iter()
                .map(|tag| canonical(tag))
                .collect::<Result<_, _>>()?,
            templates,
        })
    }
    pub fn locale(&self) -> &str {
        &self.locale
    }
}
fn canonical(tag: &str) -> Result<String, Error> {
    formatjs_intl_locale::matcher::canonicalize_data_locale(tag)
        .map_err(|error| Error::InvalidData(error.to_string()))
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Part {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub value: Vec<u16>,
}
#[derive(Serialize)]
pub struct ResolvedOptions {
    pub locale: String,
    #[serde(rename = "type")]
    pub kind: Type,
    pub style: Style,
}
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinPlan {
    pub separator: String,
    pub last_separator: String,
}

pub struct ListFormat {
    templates: Arc<Templates>,
    locale: String,
    options: Options,
}
impl ListFormat {
    pub fn new(data: Arc<LocalePatterns>, options: Options) -> Self {
        Self {
            locale: data.locale.clone(),
            templates: Arc::clone(&data.templates[options.kind.key()][options.style.key()]),
            options,
        }
    }
    pub(crate) fn locale(&self) -> &str {
        &self.locale
    }
    pub(crate) fn options(&self) -> &Options {
        &self.options
    }
    pub fn resolved_options(&self) -> ResolvedOptions {
        // ECMA-402 §14.3.2 steps 3–5 return locale, type, and style in order.
        // https://tc39.es/ecma402/#sec-Intl.ListFormat.prototype.resolvedoptions
        ResolvedOptions {
            locale: self.locale.clone(),
            kind: self.options.kind,
            style: self.options.style,
        }
    }
    /// Fixed forward templates for lists with at least three elements.
    pub fn join_plan(&self) -> Option<JoinPlan> {
        let start = self.templates.start.fixed_separator()?;
        let middle = self.templates.middle.fixed_separator()?;
        let end = self.templates.end.fixed_separator()?;
        if start != middle {
            return None;
        }
        Some(JoinPlan {
            separator: String::from_utf16(middle).ok()?,
            last_separator: String::from_utf16(end).ok()?,
        })
    }
    fn visit_parts<T: AsRef<[u16]>>(&self, list: &[T], mut visit: impl FnMut(bool, &[u16])) {
        // ECMA-402 §14.5.2 steps 1–2, 4–8: an empty list has no parts.
        // A single empty string produces one element record.
        // https://tc39.es/ecma402/#sec-createpartsfromlist
        if list.is_empty() {
            return;
        }
        if list.len() == 1 {
            visit(true, list[0].as_ref());
            return;
        }
        let templates = &self.templates;
        let last = list[list.len() - 1].as_ref();
        // Forward joins can stream borrowed slices without traversal storage.
        if list.len() == 2 {
            if let Some(separator) = templates.pair.separator(last) {
                visit(true, list[0].as_ref());
                if !separator.is_empty() {
                    visit(false, separator);
                }
                visit(true, last);
                return;
            }
        } else if let (Some(start), Some(middle), Some(end)) = (
            templates.start.separator(last),
            templates.middle.separator(last),
            templates.end.separator(last),
        ) {
            visit(true, list[0].as_ref());
            if !start.is_empty() {
                visit(false, start);
            }
            for value in &list[1..list.len() - 2] {
                visit(true, value.as_ref());
                if !middle.is_empty() {
                    visit(false, middle);
                }
            }
            visit(true, list[list.len() - 2].as_ref());
            if !end.is_empty() {
                visit(false, end);
            }
            visit(true, last);
            return;
        }
        enum Node<'a> {
            Element(&'a [u16]),
            Join(&'a Pattern, usize, usize),
        }
        let mut nodes: Vec<_> = list
            .iter()
            .map(|value| Node::Element(value.as_ref()))
            .collect();
        let mut tail = list.len() - 1;
        // Steps 3–8: pair uses Pair; otherwise reverse-fold End, Middle, Start.
        // An arena delays expansion, avoiding quadratic copies and recursion.
        for index in (0..list.len() - 1).rev() {
            let pattern = if list.len() == 2 {
                &templates.pair
            } else if index == 0 {
                &templates.start
            } else if index < list.len() - 2 {
                &templates.middle
            } else {
                &templates.end
            };
            nodes.push(Node::Join(pattern, index, tail));
            tail = nodes.len() - 1;
        }
        enum Task<'a> {
            Node(usize),
            Literal(&'a [u16]),
        }
        let mut pending = vec![Task::Node(tail)];
        // ECMA-402 §14.5.1: append literals and substitute parts in pattern order.
        // https://tc39.es/ecma402/#sec-deconstructpattern
        while let Some(task) = pending.pop() {
            match task {
                Task::Literal(value) => visit(false, value),
                Task::Node(index) => match &nodes[index] {
                    Node::Element(value) => visit(true, value),
                    Node::Join(pattern, first, second) => {
                        for token in pattern
                            .for_next(list[list.len() - 1].as_ref())
                            .tokens
                            .iter()
                            .rev()
                        {
                            pending.push(match token {
                                Token::Literal(value, _) => Task::Literal(value),
                                Token::First => Task::Node(*first),
                                Token::Second => Task::Node(*second),
                            });
                        }
                    }
                },
            }
        }
    }
    fn parts_with<T: AsRef<[u16]>>(&self, list: &[T]) -> Vec<Part> {
        let mut parts = Vec::new();
        self.visit_parts(list, |element, value| {
            parts.push(Part {
                kind: if element { "element" } else { "literal" },
                value: value.to_vec(),
            });
        });
        parts
    }
    pub fn format_to_parts(&self, list: &[Vec<u16>]) -> Vec<Part> {
        self.parts_with(list)
    }
    pub(crate) fn format_to_parts_borrowed(&self, list: &[&[u16]]) -> Vec<Part> {
        self.parts_with(list)
    }
    fn format_with<T: AsRef<[u16]>>(&self, list: &[T]) -> Vec<u16> {
        // ECMA-402 §14.5.3 steps 1–4 join all part values, including empty elements.
        // https://tc39.es/ecma402/#sec-formatlist
        let input_len: usize = list.iter().map(|value| value.as_ref().len()).sum();
        // Each template substitutes both slots once, so order doesn't affect size.
        let literal_len = match list.len() {
            0 | 1 => 0,
            2 => self.templates.pair.literal_len(list[1].as_ref()),
            len => {
                let last = list[len - 1].as_ref();
                self.templates
                    .start
                    .literal_len(last)
                    .saturating_add(self.templates.end.literal_len(last))
                    .saturating_add(
                        self.templates
                            .middle
                            .literal_len(last)
                            .saturating_mul(len - 3),
                    )
            }
        };
        let capacity = input_len.saturating_add(literal_len);
        let mut result = Vec::with_capacity(capacity);
        self.visit_parts(list, |_, value| result.extend_from_slice(value));
        result
    }
    // ECMA-402 §14.5.3 concatenates the selected element and literal parts.
    // https://tc39.es/ecma402/#sec-formatlist
    pub fn format(&self, list: &[Vec<u16>]) -> Vec<u16> {
        self.format_with(list)
    }
    pub(crate) fn format_borrowed(&self, list: &[&[u16]]) -> Vec<u16> {
        self.format_with(list)
    }
    /// Stream element indices and UTF-8 literal separators without UTF-16 conversion.
    pub fn visit_indices(&self, count: usize, last: &str, mut visit: impl FnMut(ListPiece<'_>)) {
        if count == 0 {
            return;
        }
        if count == 1 {
            visit(ListPiece::Element(0));
            return;
        }
        let templates = &self.templates;
        if count == 2 {
            if let Some(separator) = templates.pair.separator_str(last) {
                visit(ListPiece::Element(0));
                if !separator.is_empty() {
                    visit(ListPiece::Literal(separator));
                }
                visit(ListPiece::Element(1));
                return;
            }
        } else if let (Some(start), Some(middle), Some(end)) = (
            templates.start.separator_str(last),
            templates.middle.separator_str(last),
            templates.end.separator_str(last),
        ) {
            visit(ListPiece::Element(0));
            if !start.is_empty() {
                visit(ListPiece::Literal(start));
            }
            for index in 1..count - 2 {
                visit(ListPiece::Element(index));
                if !middle.is_empty() {
                    visit(ListPiece::Literal(middle));
                }
            }
            visit(ListPiece::Element(count - 2));
            if !end.is_empty() {
                visit(ListPiece::Literal(end));
            }
            visit(ListPiece::Element(count - 1));
            return;
        }
        enum Node<'a> {
            Element(usize),
            Join(&'a Pattern, usize, usize),
        }
        let mut nodes: Vec<_> = (0..count).map(Node::Element).collect();
        let mut tail = count - 1;
        for index in (0..count - 1).rev() {
            let pattern = if count == 2 {
                &templates.pair
            } else if index == 0 {
                &templates.start
            } else if index < count - 2 {
                &templates.middle
            } else {
                &templates.end
            };
            nodes.push(Node::Join(pattern, index, tail));
            tail = nodes.len() - 1;
        }
        enum Task<'a> {
            Node(usize),
            Literal(&'a str),
        }
        let mut pending = vec![Task::Node(tail)];
        while let Some(task) = pending.pop() {
            match task {
                Task::Literal(value) => visit(ListPiece::Literal(value)),
                Task::Node(index) => match &nodes[index] {
                    Node::Element(index) => visit(ListPiece::Element(*index)),
                    Node::Join(pattern, first, second) => {
                        for token in pattern.for_next_str(last).tokens.iter().rev() {
                            pending.push(match token {
                                Token::Literal(_, value) => Task::Literal(value),
                                Token::First => Task::Node(*first),
                                Token::Second => Task::Node(*second),
                            });
                        }
                    }
                },
            }
        }
    }
    /// Format a list of UTF-8 strings directly without UTF-16 round-tripping.
    pub fn format_str<T: AsRef<str>>(&self, list: &[T]) -> String {
        if list.is_empty() {
            return String::new();
        }
        if list.len() == 1 {
            return list[0].as_ref().to_owned();
        }
        let last = list[list.len() - 1].as_ref();
        let input_len: usize = list.iter().map(|value| value.as_ref().len()).sum();
        let literal_len = match list.len() {
            2 => self.templates.pair.literal_utf8_len(last),
            len => self
                .templates
                .start
                .literal_utf8_len(last)
                .saturating_add(self.templates.end.literal_utf8_len(last))
                .saturating_add(
                    self.templates
                        .middle
                        .literal_utf8_len(last)
                        .saturating_mul(len - 3),
                ),
        };
        let mut result = String::with_capacity(input_len.saturating_add(literal_len));
        self.visit_indices(list.len(), last, |piece| match piece {
            ListPiece::Element(index) => result.push_str(list[index].as_ref()),
            ListPiece::Literal(value) => result.push_str(value),
        });
        result
    }
}

pub enum ListPiece<'a> {
    Element(usize),
    Literal(&'a str),
}

impl<'de> serde::Deserialize<'de> for LocalePatterns {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let pack = Pack::deserialize(deserializer)?;
        Self::from_pack(pack).map_err(serde::de::Error::custom)
    }
}

#[cfg(feature = "compiled_data")]
mod compiled_data {
    include!(env!("FORMATJS_COMPILED_LOCALES"));
}
