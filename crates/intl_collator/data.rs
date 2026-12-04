//! Static CLDR data from the existing Bazel collation pipeline. No locale registry:
//! this polyfill loads one compiled dataset, matching the TS package.
use crate::{Error, compare::CompiledTailoring};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, Mutex, OnceLock},
};
pub type Element = [i64; 5];
#[derive(Deserialize)]
pub struct Trie {
    pub value: Option<usize>,
    #[serde(default)]
    pub next: BTreeMap<u32, Trie>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prefix {
    pub prefix: Vec<u32>,
    pub code_points: Vec<u32>,
    pub elements: Vec<Element>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub co: Vec<String>,
    pub kn: Vec<String>,
    pub kf: Vec<String>,
    pub search_kf: Vec<String>,
    pub default_collation: Option<String>,
    pub sensitivity: crate::Sensitivity,
    pub ignore_punctuation: bool,
    pub search_ignore_punctuation: bool,
}
#[derive(Deserialize)]
pub struct Tailoring {
    pub rules: Vec<Vec<Value>>,
}
#[derive(Deserialize)]
pub struct PrimaryReordering {
    pub starts: Vec<i64>,
    pub codes: BTreeMap<String, usize>,
    pub trailing: i64,
}
#[derive(Deserialize)]
pub struct Data {
    pub available: Vec<String>,
    pub locales: BTreeMap<String, Metadata>,
    pub elements: Vec<Vec<Element>>,
    pub logical_resets: BTreeMap<String, Element>,
    pub prefixes: Vec<Prefix>,
    pub trie: Trie,
    pub combining_classes: Vec<[u32; 3]>,
    pub decimal_digit_zeros: Vec<u32>,
    pub numeric_ordering_element: Element,
    pub han_ranges: Vec<[u32; 3]>,
    pub han_ranks: Vec<u32>,
    pub han_implicit_start: i64,
    pub han_weight_step: i64,
    pub primary_reordering: PrimaryReordering,
    pub tailorings: BTreeMap<String, BTreeMap<String, Tailoring>>,
    #[serde(skip)]
    pub cache: Mutex<HashMap<String, Arc<CompiledTailoring>>>,
}
pub fn load() -> Result<&'static Data, Error> {
    static DATA: OnceLock<Result<Data, String>> = OnceLock::new();
    DATA.get_or_init(|| {
        let raw = include_bytes!(env!("FORMATJS_COLLATION_DATA"));
        let mut data: Data = if raw.first() == Some(&0x78) {
            let decompressed = miniz_oxide::inflate::decompress_to_vec_zlib(raw)
                .map_err(|error| format!("failed to decompress collation data: {error:?}"))?;
            serde_json::from_slice(&decompressed).map_err(|error| error.to_string())?
        } else {
            serde_json::from_slice(raw).map_err(|error| error.to_string())?
        };
        formatjs_intl_locale::matcher::include_host_locale(&mut data.available);
        Ok(data)
    })
    .as_ref()
    .map_err(|error| Error::InvalidData(error.clone()))
}
