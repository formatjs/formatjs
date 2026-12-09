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
    sync::{
        Arc, Mutex, OnceLock, RwLock,
        atomic::{AtomicU8, Ordering},
    },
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
    Word(Arc<LazyWordSegmenter>),
    Sentence(Arc<SentenceSegmenter>),
}
pub struct Segmenter {
    locale: String,
    granularity: Granularity,
    engine: Engine,
}

const SCRIPT_MY: u8 = 1 << 0;
const SCRIPT_KM: u8 = 1 << 1;
const SCRIPT_LO: u8 = 1 << 2;
const SCRIPT_TH: u8 = 1 << 3;
const SCRIPT_CJ: u8 = 1 << 4;

fn detect_complex_scripts(input: &[u16]) -> u8 {
    let mut mask = 0u8;
    let mut i = 0;
    while i < input.len() {
        let cu = input[i];
        i += 1;
        if cu < 0x0E01 {
            continue;
        }
        mask |= match cu {
            0x0E01..=0x0E4E => SCRIPT_TH,
            0x0E81..=0x0EDF => SCRIPT_LO,
            0x1000..=0x109F | 0xA9E0..=0xAA7F => SCRIPT_MY,
            0x1780..=0x17DD => SCRIPT_KM,
            0x2E80..=0x309F | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAD9 => SCRIPT_CJ,
            0xD81B | 0xD82C | 0xD83C | 0xD840..=0xD88D => {
                if let Some(&lo) = input.get(i)
                    && (0xDC00..=0xDFFF).contains(&lo)
                {
                    let cp = 0x10000 + (((cu as u32 - 0xD800) << 10) | (lo as u32 - 0xDC00));
                    match cp {
                        0x16FE2..=0x16FF6 | 0x1B001..=0x1B152 | 0x1F200 | 0x20000..=0x33479 => {
                            SCRIPT_CJ
                        }
                        _ => 0,
                    }
                } else {
                    0
                }
            }
            _ => 0,
        };
    }
    mask
}

#[cfg(compressed_cjdict)]
mod cjdict_provider {
    use icu_provider::prelude::*;
    use icu_segmenter::provider::{SegmenterDictionaryAutoV1, UCharDictionaryBreakData};
    use std::sync::OnceLock;
    use zerovec::ZeroVec;

    pub(crate) fn load_cjdict(
        req: DataRequest,
    ) -> Result<DataResponse<SegmenterDictionaryAutoV1>, DataError> {
        if req.id.marker_attributes.as_str() != "cjdict" {
            return Err(
                DataErrorKind::IdentifierNotFound.with_req(SegmenterDictionaryAutoV1::INFO, req)
            );
        }
        static RAW: OnceLock<Result<Box<[u8]>, String>> = OnceLock::new();
        let bytes = RAW
            .get_or_init(|| {
                formatjs_intl_data::decompress_lzma1_up_to(
                    include_bytes!(env!("FORMATJS_CJDICT_LZMA")),
                    usize::MAX,
                )
                .map(Vec::into_boxed_slice)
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

mod complex_provider {
    use icu_provider::prelude::*;
    use icu_segmenter::provider::{
        Baked, SegmenterBreakGraphemeClusterV1, SegmenterBreakWordOverrideV1, SegmenterBreakWordV1,
        SegmenterDictionaryAutoV1, SegmenterLstmAutoV1,
    };

    pub(crate) struct NonComplexWordProvider;

    macro_rules! delegate_baked {
        ($provider:ty, $marker:ty) => {
            impl DataProvider<$marker> for $provider {
                fn load(&self, req: DataRequest) -> Result<DataResponse<$marker>, DataError> {
                    DataProvider::<$marker>::load(&Baked, req)
                }
            }
        };
    }

    delegate_baked!(NonComplexWordProvider, SegmenterBreakWordV1);
    delegate_baked!(NonComplexWordProvider, SegmenterBreakWordOverrideV1);
    delegate_baked!(NonComplexWordProvider, SegmenterBreakGraphemeClusterV1);

    pub(crate) struct SelectiveComplexProvider {
        pub(crate) mask: u8,
    }

    impl DataProvider<SegmenterDictionaryAutoV1> for SelectiveComplexProvider {
        fn load(
            &self,
            req: DataRequest,
        ) -> Result<DataResponse<SegmenterDictionaryAutoV1>, DataError> {
            if self.mask & super::SCRIPT_CJ == 0 {
                return Err(DataErrorKind::IdentifierNotFound
                    .with_req(SegmenterDictionaryAutoV1::INFO, req));
            }
            #[cfg(compressed_cjdict)]
            {
                super::cjdict_provider::load_cjdict(req)
            }
            #[cfg(not(compressed_cjdict))]
            {
                DataProvider::<SegmenterDictionaryAutoV1>::load(&Baked, req)
            }
        }
    }

    impl DataProvider<SegmenterLstmAutoV1> for SelectiveComplexProvider {
        fn load(&self, req: DataRequest) -> Result<DataResponse<SegmenterLstmAutoV1>, DataError> {
            let attr = req.id.marker_attributes.as_str();
            let bit = if attr.starts_with("Burmese_") {
                super::SCRIPT_MY
            } else if attr.starts_with("Khmer_") {
                super::SCRIPT_KM
            } else if attr.starts_with("Lao_") {
                super::SCRIPT_LO
            } else if attr.starts_with("Thai_") {
                super::SCRIPT_TH
            } else {
                0
            };
            if self.mask & bit == 0 {
                return Err(
                    DataErrorKind::IdentifierNotFound.with_req(SegmenterLstmAutoV1::INFO, req)
                );
            }
            DataProvider::<SegmenterLstmAutoV1>::load(&Baked, req)
        }
    }
}

struct LazyWordSegmenter {
    loaded: AtomicU8,
    segmenter: RwLock<WordSegmenter>,
}

impl LazyWordSegmenter {
    fn new(content_locale: &LanguageIdentifier) -> Result<Self, Error> {
        let mut opts = WordBreakOptions::default();
        opts.content_locale = Some(content_locale);
        let segmenter = WordSegmenter::try_new_for_non_complex_scripts_unstable(
            &complex_provider::NonComplexWordProvider,
            opts,
        )
        .map_err(|error| Error::InvalidData(error.to_string()))?;
        Ok(Self {
            loaded: AtomicU8::new(0),
            segmenter: RwLock::new(segmenter),
        })
    }

    fn ensure_loaded(&self, needed: u8) {
        if needed & !self.loaded.load(Ordering::Acquire) == 0 {
            return;
        }
        let mut guard = self.segmenter.write().unwrap_or_else(|e| e.into_inner());
        let already = self.loaded.load(Ordering::Relaxed);
        let missing = needed & !already;
        if missing == 0 {
            return;
        }
        let provider = complex_provider::SelectiveComplexProvider { mask: missing };
        let res = if missing & SCRIPT_CJ != 0 {
            // SCRIPT_CJ is only in `missing` when `ja` has not yet been loaded.
            guard.load_auto_unstable(&provider)
        } else {
            // Only load missing SEA LSTM models without touching `ja`.
            guard.load_lstm_unstable(&provider)
        };
        if res.is_ok() {
            self.loaded.store(already | missing, Ordering::Release);
        }
    }
}

fn cached_word_segmenter(
    data_locale: &str,
    content_locale: &LanguageIdentifier,
) -> Result<Arc<LazyWordSegmenter>, Error> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<LazyWordSegmenter>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(hit) = guard.get(data_locale)
    {
        return Ok(Arc::clone(hit));
    }
    let built = Arc::new(LazyWordSegmenter::new(content_locale)?);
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
                let needed = detect_complex_scripts(&input);
                if needed != 0 {
                    segmenter.ensure_loaded(needed);
                }
                let guard = segmenter
                    .segmenter
                    .read()
                    .unwrap_or_else(|e| e.into_inner());
                let mut iterator = guard.as_borrowed().segment_utf16(&input);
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
