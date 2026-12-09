//! ECMA-402 Segmenter over UTF-16. ICU4X owns Unicode boundary selection;
//! host adapters supply observable coercion, brands and ordinary JS objects.

use icu_locale_core::LanguageIdentifier;
use icu_properties::{
    CodePointMapData, CodePointSetData,
    props::{Alphabetic, WordBreak},
};
use icu_segmenter::{
    GraphemeClusterSegmenter, SentenceSegmenter, WordSegmenter,
    options::{SentenceBreakOptions, WordBreakOptions},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
};

mod data_generated;
pub mod ffi;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidLocale,
    InvalidData(String),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Granularity {
    #[default]
    Grapheme,
    Word,
    Sentence,
}
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum LocaleMatcher {
    #[serde(rename = "best fit")]
    #[default]
    BestFit,
    #[serde(rename = "lookup")]
    Lookup,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Options {
    #[serde(default)]
    pub locale_matcher: LocaleMatcher,
    #[serde(default)]
    pub granularity: Granularity,
}
#[derive(Serialize)]
pub struct ResolvedOptions {
    pub locale: String,
    pub granularity: Granularity,
}
enum Engine {
    Grapheme,
    Word(Arc<WordSegmenter>),
    Sentence(Arc<SentenceSegmenter>),
}
pub struct Segmenter {
    locale: String,
    granularity: Granularity,
    engine: Engine,
}

#[cfg(compressed_cjdict)]
mod cjdict_provider {
    use icu_provider::prelude::*;
    use icu_segmenter::provider::{
        Baked, SegmenterBreakGraphemeClusterV1, SegmenterBreakWordOverrideV1, SegmenterBreakWordV1,
        SegmenterDictionaryAutoV1, SegmenterLstmAutoV1, UCharDictionaryBreakData,
    };
    use std::sync::OnceLock;
    use zerovec::ZeroVec;

    pub(crate) struct CompressedCjDictProvider;

    macro_rules! delegate_baked {
        ($marker:ty) => {
            impl DataProvider<$marker> for CompressedCjDictProvider {
                fn load(&self, req: DataRequest) -> Result<DataResponse<$marker>, DataError> {
                    DataProvider::<$marker>::load(&Baked, req)
                }
            }
        };
    }

    delegate_baked!(SegmenterBreakWordV1);
    delegate_baked!(SegmenterBreakWordOverrideV1);
    delegate_baked!(SegmenterLstmAutoV1);
    delegate_baked!(SegmenterBreakGraphemeClusterV1);

    impl DataProvider<SegmenterDictionaryAutoV1> for CompressedCjDictProvider {
        fn load(
            &self,
            req: DataRequest,
        ) -> Result<DataResponse<SegmenterDictionaryAutoV1>, DataError> {
            if req.id.marker_attributes.as_str() != "cjdict" {
                return Err(DataErrorKind::IdentifierNotFound
                    .with_req(SegmenterDictionaryAutoV1::INFO, req));
            }
            static RAW: OnceLock<Result<Vec<u8>, String>> = OnceLock::new();
            let bytes = RAW
                .get_or_init(|| {
                    formatjs_intl_data::decompress_lzma1_up_to(
                        include_bytes!(env!("FORMATJS_CJDICT_LZMA")),
                        usize::MAX,
                    )
                })
                .as_ref()
                .map_err(|_| DataError::custom("cjdict decompress failed"))?;
            let trie_data = ZeroVec::<u16>::parse_bytes(bytes)
                .map_err(|_| DataError::custom("cjdict invalid alignment"))?;
            Ok(DataResponse {
                metadata: Default::default(),
                payload: DataPayload::from_owned(UCharDictionaryBreakData { trie_data }),
            })
        }
    }
}

fn cached_word_segmenter(
    data_locale: &str,
    content_locale: &LanguageIdentifier,
) -> Result<Arc<WordSegmenter>, Error> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<WordSegmenter>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(hit) = guard.get(data_locale)
    {
        return Ok(Arc::clone(hit));
    }
    let mut opts = WordBreakOptions::default();
    opts.content_locale = Some(content_locale);
    #[cfg(compressed_cjdict)]
    let segmenter =
        WordSegmenter::try_new_auto_unstable(&cjdict_provider::CompressedCjDictProvider, opts)
            .map_err(|error| Error::InvalidData(error.to_string()))?;
    #[cfg(not(compressed_cjdict))]
    let segmenter =
        WordSegmenter::try_new_auto(opts).map_err(|error| Error::InvalidData(error.to_string()))?;
    let built = Arc::new(segmenter);
    if let Ok(mut guard) = cache.lock() {
        return Ok(Arc::clone(
            guard
                .entry(data_locale.to_owned())
                .or_insert_with(|| Arc::clone(&built)),
        ));
    }
    Ok(built)
}

fn cached_sentence_segmenter(
    data_locale: &str,
    content_locale: &LanguageIdentifier,
) -> Result<Arc<SentenceSegmenter>, Error> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<SentenceSegmenter>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(hit) = guard.get(data_locale)
    {
        return Ok(Arc::clone(hit));
    }
    let mut opts = SentenceBreakOptions::default();
    opts.content_locale = Some(content_locale);
    let built = Arc::new(
        SentenceSegmenter::try_new(opts).map_err(|error| Error::InvalidData(error.to_string()))?,
    );
    if let Ok(mut guard) = cache.lock() {
        return Ok(Arc::clone(
            guard
                .entry(data_locale.to_owned())
                .or_insert_with(|| Arc::clone(&built)),
        ));
    }
    Ok(built)
}
// ECMA-402 §19.2.3: locale coverage has no Unicode extension keys.
// https://tc39.es/ecma402/#sec-intl.segmenter-internal-slots
pub fn available_locales() -> &'static [String] {
    segmenter_locales().as_slice()
}

fn segmenter_locales() -> &'static formatjs_intl_locale::matcher::AvailableLocales {
    static AVAILABLE: OnceLock<formatjs_intl_locale::matcher::AvailableLocales> = OnceLock::new();
    AVAILABLE.get_or_init(|| {
        let available = data_generated::AVAILABLE_LOCALES
            .lines()
            .map(str::to_owned)
            .collect();
        formatjs_intl_locale::matcher::AvailableLocales::with_host_locale(available)
    })
}
pub fn supported_locales(requested: &[String]) -> Result<Vec<String>, Error> {
    let requested = formatjs_intl_getcanonicallocales::get_canonical_locales(requested)
        .map_err(|_| Error::InvalidLocale)?;
    Ok(formatjs_intl_locale::matcher::supported(
        available_locales(),
        &requested,
    ))
}
impl Segmenter {
    pub fn new(requested: &[String], options: &Options) -> Result<Self, Error> {
        // ResolveOptions: canonical requested tags, no relevant extension keys.
        // https://tc39.es/ecma402/#sec-intl.segmenter
        let requested = formatjs_intl_getcanonicallocales::get_canonical_locales(requested)
            .map_err(|_| Error::InvalidLocale)?;
        let locale = match options.locale_matcher {
            LocaleMatcher::Lookup => {
                formatjs_intl_locale::matcher::lookup(available_locales(), &requested)
            }
            LocaleMatcher::BestFit => {
                formatjs_intl_locale::matcher::best_fit(available_locales(), &requested)
                    .map_err(|_| Error::InvalidLocale)?
            }
        }
        .or_else(|| formatjs_intl_locale::matcher::host_default(available_locales()))
        .unwrap_or_else(|| "en".into());
        let data_locale = segmenter_locales().data_locale(&locale);
        let content_locale: LanguageIdentifier =
            data_locale.parse().map_err(|_| Error::InvalidLocale)?;
        // FindBoundary is locale-sensitive and implementation-defined. Keep
        // ICU's content-locale tailorings and automatic complex-script models.
        // https://tc39.es/ecma402/#sec-findboundary
        let engine = match options.granularity {
            Granularity::Grapheme => Engine::Grapheme,
            Granularity::Word => Engine::Word(cached_word_segmenter(data_locale, &content_locale)?),
            Granularity::Sentence => {
                Engine::Sentence(cached_sentence_segmenter(data_locale, &content_locale)?)
            }
        };
        Ok(Self {
            locale,
            granularity: options.granularity,
            engine,
        })
    }
    pub fn resolved_options(&self) -> ResolvedOptions {
        ResolvedOptions {
            locale: self.locale.clone(),
            granularity: self.granularity,
        }
    }
    pub fn segment(&self, input: Vec<u16>) -> Segments {
        // CreateSegmentsObject retains the original code units. Precompute its
        // boundary index once; iterators and containing() share immutable data.
        // https://tc39.es/ecma402/#sec-createsegmentsobject
        let mut boundaries = Vec::new();
        match &self.engine {
            Engine::Grapheme => {
                let indices: Vec<_> = GraphemeClusterSegmenter::new()
                    .segment_utf16(&input)
                    .collect();
                for pair in indices.windows(2) {
                    boundaries.push(Boundary {
                        start: pair[0],
                        end: pair[1],
                        word_like: None,
                    });
                }
            }
            Engine::Sentence(segmenter) => {
                let indices: Vec<_> = segmenter.as_borrowed().segment_utf16(&input).collect();
                for pair in indices.windows(2) {
                    boundaries.push(Boundary {
                        start: pair[0],
                        end: pair[1],
                        word_like: None,
                    });
                }
            }
            Engine::Word(segmenter) => {
                let mut iterator = segmenter.as_borrowed().segment_utf16(&input);
                let mut start = iterator.next().unwrap_or(0);
                while let Some(end) = iterator.next() {
                    boundaries.push(Boundary {
                        start,
                        end,
                        word_like: Some(word_like(&input[start..end])),
                    });
                    start = end;
                }
            }
        }
        Segments(Arc::new(SegmentsData { input, boundaries }))
    }
}
fn word_like(input: &[u16]) -> bool {
    // ICU4C/J statuses use Word_Break classes, not General_Category numbers.
    // Do not inherit ICU4X status: Format characters can retain a prior word status.
    // https://github.com/unicode-org/icu/blob/release-78.1/icu4c/source/data/brkitr/rules/word.txt
    let properties = CodePointMapData::<WordBreak>::new();
    let mut extenders = 0;
    let alphabetic = CodePointSetData::new::<Alphabetic>();
    for ch in char::decode_utf16(input.iter().copied()).filter_map(Result::ok) {
        match properties.get(ch) {
            WordBreak::ALetter
            | WordBreak::HebrewLetter
            | WordBreak::Numeric
            | WordBreak::Katakana => return true,
            WordBreak::ExtendNumLet => extenders += 1,
            WordBreak::Extend | WordBreak::Format | WordBreak::ZWJ => {}
            _ if alphabetic.contains(ch) => return true,
            _ => {}
        }
    }
    extenders >= 2
}

struct Boundary {
    start: usize,
    end: usize,
    word_like: Option<bool>,
}
struct SegmentsData {
    input: Vec<u16>,
    boundaries: Vec<Boundary>,
}
#[derive(Clone)]
pub struct Segments(Arc<SegmentsData>);
pub struct SegmentData<'a> {
    pub segment: &'a [u16],
    pub index: usize,
    pub input: &'a [u16],
    pub is_word_like: Option<bool>,
}
impl Segments {
    pub fn input(&self) -> &[u16] {
        &self.0.input
    }
    pub fn len(&self) -> usize {
        self.0.boundaries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.boundaries.is_empty()
    }
    pub fn record(&self, index: usize) -> Option<SegmentData<'_>> {
        let boundary = self.0.boundaries.get(index)?;
        // ECMA-402 §19.7.1 steps 1–11: slice the original string, retain its
        // UTF-16 start index/input, and expose isWordLike only for word mode.
        // ICU's status excludes punctuation/space as recommended by the spec.
        // https://tc39.es/ecma402/#sec-createsegmentdataobject
        Some(SegmentData {
            segment: &self.0.input[boundary.start..boundary.end],
            index: boundary.start,
            input: &self.0.input,
            is_word_like: boundary.word_like,
        })
    }
    pub fn iter(&self) -> impl Iterator<Item = SegmentData<'_>> {
        (0..self.len()).map(|index| self.record(index).expect("index from boundary table"))
    }
    pub fn containing(&self, index: usize) -> Option<SegmentData<'_>> {
        // containing 7–10: reject past-end indices; find the immediately enclosing
        // UTF-16 boundaries, including a code unit inside a surrogate pair.
        // Host adapters perform ToIntegerOrInfinity first (step 6).
        // https://tc39.es/ecma402/#sec-%intlsegmentsprototype%.containing
        if index >= self.0.input.len() {
            return None;
        }
        let found = self
            .0
            .boundaries
            .partition_point(|boundary| boundary.start <= index);
        found.checked_sub(1).and_then(|index| self.record(index))
    }
    pub fn cursor(&self) -> Cursor {
        // Each iterator starts at zero and retains the input independently.
        // https://tc39.es/ecma402/#sec-%intlsegmentsprototype%-%symbol.iterator%
        Cursor {
            segments: self.clone(),
            position: 0,
        }
    }
}
pub struct Cursor {
    segments: Segments,
    position: usize,
}
impl Cursor {
    pub fn next_record(&mut self) -> Option<SegmentData<'_>> {
        // next 6–11: exhaustion stays exhausted; advance before returning data.
        // https://tc39.es/ecma402/#sec-%intlsegmentiteratorprototype%.next
        if self.position >= self.segments.len() {
            return None;
        }
        let index = self.position;
        self.position += 1;
        self.segments.record(index)
    }
}
