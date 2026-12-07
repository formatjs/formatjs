//! Static CLDR data from the existing Bazel collation pipeline. No locale registry:
//! this polyfill loads one compiled dataset, matching the TS package.
use crate::{Error, Sensitivity, compare::CompiledTailoring};
use serde::{
    Deserialize, Deserializer,
    de::{self, IgnoredAny, SeqAccess, Visitor},
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    fmt,
    sync::{Arc, Mutex, OnceLock},
};

pub type Element = [i64; 5];

#[derive(Clone, Copy)]
pub struct CompactElement {
    primary: u32,
    secondary: u16,
    tertiary: u16,
    flags: u8,
}

impl CompactElement {
    #[inline]
    pub fn to_element(self) -> Element {
        [
            i64::from(self.primary),
            i64::from(self.secondary),
            i64::from(self.tertiary),
            0,
            i64::from(self.flags),
        ]
    }
}

pub struct FlatElements {
    offsets: Vec<u32>,
    items: Vec<CompactElement>,
}

impl FlatElements {
    #[inline]
    pub fn get(&self, index: usize) -> Vec<Element> {
        let start = self.offsets[index] as usize;
        let end = self.offsets[index + 1] as usize;
        self.items[start..end]
            .iter()
            .map(|e| e.to_element())
            .collect()
    }
}

/// BFS-ordered flat trie where edge `i` leads directly to node `i + 1`.
pub struct FlatTrie {
    node_values: Vec<u32>,
    node_edge_starts: Vec<u32>,
    edge_code_points: Vec<u32>,
    /// Direct child node index (0 = absent) for ASCII code points at root.
    root_ascii: [u32; 128],
}

impl FlatTrie {
    fn new(node_values: Vec<u32>, node_edge_starts: Vec<u32>, edge_code_points: Vec<u32>) -> Self {
        let mut root_ascii = [0u32; 128];
        if node_edge_starts.len() >= 2 {
            let start = node_edge_starts[0] as usize;
            let end = node_edge_starts[1] as usize;
            for (pos, &cp) in edge_code_points[start..end].iter().enumerate() {
                if cp >= 128 {
                    break;
                }
                root_ascii[cp as usize] = (start + pos + 1) as u32;
            }
        }
        Self {
            node_values,
            node_edge_starts,
            edge_code_points,
            root_ascii,
        }
    }

    #[inline]
    pub fn longest_match(&self, input: &[u32]) -> Option<(usize, usize)> {
        let (&first, rest) = input.split_first()?;
        let mut node = if first < 128 {
            let child = self.root_ascii[first as usize] as usize;
            if child == 0 {
                return None;
            }
            child
        } else {
            let start = self.node_edge_starts[0] as usize;
            let end = self.node_edge_starts[1] as usize;
            let Ok(pos) = self.edge_code_points[start..end].binary_search(&first) else {
                return None;
            };
            start + pos + 1
        };
        let mut matched = None;
        let value = self.node_values[node];
        if value != u32::MAX {
            matched = Some((value as usize, 1));
        }
        for (offset, &point) in rest.iter().enumerate() {
            let start = self.node_edge_starts[node] as usize;
            let end = self.node_edge_starts[node + 1] as usize;
            let Ok(pos) = self.edge_code_points[start..end].binary_search(&point) else {
                break;
            };
            node = start + pos + 1;
            let value = self.node_values[node];
            if value != u32::MAX {
                matched = Some((value as usize, offset + 2));
            }
        }
        matched
    }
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
    pub sensitivity: Sensitivity,
    pub ignore_punctuation: bool,
    pub search_ignore_punctuation: bool,
}

#[derive(Deserialize)]
pub struct PrimaryReordering {
    pub starts: Vec<i64>,
    pub codes: BTreeMap<String, usize>,
    pub trailing: i64,
}

pub enum TailoringSource {
    Compressed { offset: usize, len: usize },
    Inline(Vec<Vec<Value>>),
}

pub struct Data {
    pub available: Vec<String>,
    pub locales: BTreeMap<String, Metadata>,
    pub elements: FlatElements,
    pub logical_resets: BTreeMap<String, Element>,
    pub prefixes: Vec<Prefix>,
    pub trie: FlatTrie,
    pub combining_classes: Vec<[u32; 3]>,
    pub decimal_digit_zeros: Vec<u32>,
    pub numeric_ordering_element: Element,
    pub han_ranges: Vec<[u32; 3]>,
    pub han_ranks: Vec<u32>,
    pub han_implicit_start: i64,
    pub han_weight_step: i64,
    pub primary_reordering: PrimaryReordering,
    tailorings: BTreeMap<String, BTreeMap<String, TailoringSource>>,
    raw_tailorings: &'static [u8],
    pub cache: Mutex<HashMap<String, Arc<CompiledTailoring>>>,
}

pub enum TailoringRule {
    SettingBackwards(bool),
    SettingReorder(Vec<String>),
    SettingStrength(bool),
    SettingSuppressContractions(Vec<u32>),
    SettingImport(String),
    Reset {
        value: String,
        before: Option<usize>,
    },
    Relation {
        level: u8,
        text: String,
        extension: String,
        prefix: String,
    },
    Other,
}

fn parse_level(s: &str) -> u8 {
    match s {
        "primary" => 0,
        "secondary" => 1,
        "tertiary" => 2,
        "quaternary" => 3,
        _ => 4,
    }
}

fn drain_seq<'de, A: SeqAccess<'de>>(seq: &mut A) -> Result<(), A::Error> {
    while seq.next_element::<IgnoredAny>()?.is_some() {}
    Ok(())
}

impl<'de> Deserialize<'de> for TailoringRule {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RuleVisitor;
        impl<'de> Visitor<'de> for RuleVisitor {
            type Value = TailoringRule;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a tailoring rule array")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let Some(kind) = seq.next_element::<String>()? else {
                    return Ok(TailoringRule::Other);
                };
                let rule = match kind.as_str() {
                    "setting" => {
                        let key = seq.next_element::<Option<String>>()?.flatten();
                        match key.as_deref() {
                            Some("backwards") => {
                                let val = seq.next_element::<Option<String>>()?.flatten();
                                TailoringRule::SettingBackwards(val.as_deref() == Some("2"))
                            }
                            Some("reorder") => {
                                let val = seq.next_element::<Option<Vec<Value>>>()?.flatten();
                                let codes = val
                                    .unwrap_or_default()
                                    .into_iter()
                                    .filter_map(|v| match v {
                                        Value::String(s) => Some(s),
                                        _ => None,
                                    })
                                    .collect();
                                TailoringRule::SettingReorder(codes)
                            }
                            Some("strength") => {
                                let val = seq.next_element::<Option<String>>()?.flatten();
                                TailoringRule::SettingStrength(val.as_deref() == Some("3"))
                            }
                            Some("suppressContractions") => {
                                let val = seq.next_element::<Option<Vec<Value>>>()?.flatten();
                                let points = val
                                    .unwrap_or_default()
                                    .into_iter()
                                    .filter_map(|v| v.as_u64().map(|p| p as u32))
                                    .collect();
                                TailoringRule::SettingSuppressContractions(points)
                            }
                            Some("import") => {
                                let val = seq
                                    .next_element::<Option<String>>()?
                                    .flatten()
                                    .unwrap_or_default();
                                TailoringRule::SettingImport(val)
                            }
                            _ => TailoringRule::Other,
                        }
                    }
                    "reset" => {
                        let value = seq
                            .next_element::<Option<String>>()?
                            .flatten()
                            .unwrap_or_default();
                        let before = seq
                            .next_element::<Option<Value>>()?
                            .flatten()
                            .and_then(|v| v.as_u64())
                            .map(|v| v as usize);
                        TailoringRule::Reset { value, before }
                    }
                    "relation" => {
                        let level_str = seq
                            .next_element::<Option<String>>()?
                            .flatten()
                            .unwrap_or_default();
                        let text = seq
                            .next_element::<Option<String>>()?
                            .flatten()
                            .unwrap_or_default();
                        let extension = seq
                            .next_element::<Option<String>>()?
                            .flatten()
                            .unwrap_or_default();
                        let prefix = seq
                            .next_element::<Option<String>>()?
                            .flatten()
                            .unwrap_or_default();
                        TailoringRule::Relation {
                            level: parse_level(&level_str),
                            text,
                            extension,
                            prefix,
                        }
                    }
                    _ => TailoringRule::Other,
                };
                drain_seq(&mut seq)?;
                Ok(rule)
            }
        }
        deserializer.deserialize_seq(RuleVisitor)
    }
}

fn rule_from_values(rule: &[Value]) -> TailoringRule {
    let text = |idx: usize| rule.get(idx).and_then(Value::as_str).unwrap_or("");
    match text(0) {
        "setting" => match text(1) {
            "backwards" => TailoringRule::SettingBackwards(text(2) == "2"),
            "reorder" => {
                let codes = rule
                    .get(2)
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                TailoringRule::SettingReorder(codes)
            }
            "strength" => TailoringRule::SettingStrength(text(2) == "3"),
            "suppressContractions" => {
                let points = rule
                    .get(2)
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(Value::as_u64)
                            .map(|p| p as u32)
                            .collect()
                    })
                    .unwrap_or_default();
                TailoringRule::SettingSuppressContractions(points)
            }
            "import" => TailoringRule::SettingImport(text(2).to_owned()),
            _ => TailoringRule::Other,
        },
        "reset" => TailoringRule::Reset {
            value: text(1).to_owned(),
            before: rule.get(2).and_then(Value::as_u64).map(|v| v as usize),
        },
        "relation" => TailoringRule::Relation {
            level: parse_level(text(1)),
            text: text(2).to_owned(),
            extension: text(3).to_owned(),
            prefix: text(4).to_owned(),
        },
        _ => TailoringRule::Other,
    }
}

impl Data {
    pub fn has_tailoring(&self, locale: &str, collation: &str) -> bool {
        self.tailorings
            .get(locale)
            .is_some_and(|values| values.contains_key(collation))
    }

    pub fn for_each_tailoring_rule(
        &self,
        locale: &str,
        collation: &str,
        mut f: impl FnMut(TailoringRule),
    ) -> bool {
        let Some(source) = self.tailorings.get(locale).and_then(|m| m.get(collation)) else {
            return false;
        };
        match source {
            TailoringSource::Compressed { offset, len } => {
                let Some(slice) = self.raw_tailorings.get(*offset..*offset + *len) else {
                    return false;
                };
                let Ok(decompressed) = miniz_oxide::inflate::decompress_to_vec_zlib(slice) else {
                    return false;
                };
                struct StreamVisitor<'a, F: FnMut(TailoringRule)> {
                    f: &'a mut F,
                }
                impl<'de, 'a, F: FnMut(TailoringRule)> Visitor<'de> for StreamVisitor<'a, F> {
                    type Value = ();
                    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                        formatter.write_str("a sequence of tailoring rules")
                    }
                    fn visit_seq<A: SeqAccess<'de>>(
                        self,
                        mut seq: A,
                    ) -> Result<Self::Value, A::Error> {
                        while let Some(rule) = seq.next_element::<TailoringRule>()? {
                            (self.f)(rule);
                        }
                        Ok(())
                    }
                }
                let mut de = serde_json::Deserializer::from_slice(&decompressed);
                de::Deserializer::deserialize_seq(&mut de, StreamVisitor { f: &mut f }).is_ok()
            }
            TailoringSource::Inline(rules) => {
                for rule in rules {
                    f(rule_from_values(rule));
                }
                true
            }
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| "collation binary offset overflow".to_owned())?;
        let slice = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| "unexpected EOF in collation binary".to_owned())?;
        self.pos = end;
        Ok(slice)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn bool(&mut self) -> Result<bool, String> {
        Ok(self.u8()? != 0)
    }
    fn u32(&mut self) -> Result<u32, String> {
        let b: [u8; 4] = self.take(4)?.try_into().unwrap();
        Ok(u32::from_le_bytes(b))
    }
    fn i64(&mut self) -> Result<i64, String> {
        let b: [u8; 8] = self.take(8)?.try_into().unwrap();
        Ok(i64::from_le_bytes(b))
    }
    fn str(&mut self) -> Result<String, String> {
        let len = self.u32()? as usize;
        let bytes = self.take(len)?;
        std::str::from_utf8(bytes)
            .map(str::to_owned)
            .map_err(|e| format!("invalid utf8 in collation binary: {e}"))
    }
    fn str_vec(&mut self) -> Result<Vec<String>, String> {
        let len = self.u32()? as usize;
        let mut out = Vec::with_capacity(len);
        for _ in 0..len {
            out.push(self.str()?);
        }
        Ok(out)
    }
    fn element(&mut self) -> Result<Element, String> {
        Ok([
            self.i64()?,
            self.i64()?,
            self.i64()?,
            self.i64()?,
            self.i64()?,
        ])
    }
}

fn decode_binary(raw: &'static [u8]) -> Result<Data, String> {
    if raw.len() < 9 || &raw[0..5] != b"FJCL\x01" {
        return Err("invalid collation binary header".to_owned());
    }
    let base_len = u32::from_le_bytes(raw[5..9].try_into().unwrap()) as usize;
    let base_end = 9usize
        .checked_add(base_len)
        .filter(|&end| end <= raw.len())
        .ok_or_else(|| "collation binary truncated".to_owned())?;
    let base_bytes = miniz_oxide::inflate::decompress_to_vec_zlib(&raw[9..base_end])
        .map_err(|e| format!("failed to decompress collation base section: {e:?}"))?;
    let raw_tailorings = &raw[base_end..];

    let mut r = Reader::new(&base_bytes);

    // 1. available
    let available = r.str_vec()?;

    // 2. locales
    let locale_count = r.u32()? as usize;
    let mut locales = BTreeMap::new();
    for _ in 0..locale_count {
        let tag = r.str()?;
        let co = r.str_vec()?;
        let kn = r.str_vec()?;
        let kf = r.str_vec()?;
        let search_kf = r.str_vec()?;
        let default_collation = if r.bool()? { Some(r.str()?) } else { None };
        let sensitivity = match r.u8()? {
            0 => Sensitivity::Base,
            1 => Sensitivity::Accent,
            2 => Sensitivity::Case,
            3 => Sensitivity::Variant,
            tag => return Err(format!("invalid sensitivity tag: {tag}")),
        };
        let ignore_punctuation = r.bool()?;
        let search_ignore_punctuation = r.bool()?;
        locales.insert(
            tag,
            Metadata {
                co,
                kn,
                kf,
                search_kf,
                default_collation,
                sensitivity,
                ignore_punctuation,
                search_ignore_punctuation,
            },
        );
    }

    // 3. flat elements
    let group_count = r.u32()? as usize;
    let group_lens = r.take(group_count)?;
    let mut offsets = Vec::with_capacity(group_count + 1);
    let mut running = 0u32;
    offsets.push(0);
    for &len in group_lens {
        running += u32::from(len);
        offsets.push(running);
    }
    let elem_count = r.u32()? as usize;
    let primaries_bytes = r.take(elem_count * 4)?;
    let secondaries_bytes = r.take(elem_count * 2)?;
    let tertiaries_bytes = r.take(elem_count * 2)?;
    let flags_bytes = r.take(elem_count)?;
    let mut items = Vec::with_capacity(elem_count);
    for i in 0..elem_count {
        let primary = u32::from_le_bytes(primaries_bytes[i * 4..i * 4 + 4].try_into().unwrap());
        let secondary = u16::from_le_bytes(secondaries_bytes[i * 2..i * 2 + 2].try_into().unwrap());
        let tertiary = u16::from_le_bytes(tertiaries_bytes[i * 2..i * 2 + 2].try_into().unwrap());
        let flags = flags_bytes[i];
        items.push(CompactElement {
            primary,
            secondary,
            tertiary,
            flags,
        });
    }
    let elements = FlatElements { offsets, items };

    // 4. logical_resets
    let reset_count = r.u32()? as usize;
    let mut logical_resets = BTreeMap::new();
    for _ in 0..reset_count {
        let k = r.str()?;
        let v = r.element()?;
        logical_resets.insert(k, v);
    }

    // 5. prefixes
    let prefix_count = r.u32()? as usize;
    let mut prefixes = Vec::with_capacity(prefix_count);
    for _ in 0..prefix_count {
        let plen = r.u32()? as usize;
        let mut prefix = Vec::with_capacity(plen);
        for _ in 0..plen {
            prefix.push(r.u32()?);
        }
        let clen = r.u32()? as usize;
        let mut code_points = Vec::with_capacity(clen);
        for _ in 0..clen {
            code_points.push(r.u32()?);
        }
        let elen = r.u32()? as usize;
        let mut elems = Vec::with_capacity(elen);
        for _ in 0..elen {
            elems.push(r.element()?);
        }
        prefixes.push(Prefix {
            prefix,
            code_points,
            elements: elems,
        });
    }

    // 6. flat BFS trie
    let node_count = r.u32()? as usize;
    let node_vals_bytes = r.take(node_count * 4)?;
    let mut node_values = Vec::with_capacity(node_count);
    for chunk in node_vals_bytes.chunks_exact(4) {
        node_values.push(u32::from_le_bytes(chunk.try_into().unwrap()));
    }
    let node_lens_bytes = r.take(node_count * 4)?;
    let mut node_edge_starts = Vec::with_capacity(node_count + 1);
    let mut edge_acc = 0u32;
    node_edge_starts.push(0);
    for chunk in node_lens_bytes.chunks_exact(4) {
        edge_acc += u32::from_le_bytes(chunk.try_into().unwrap());
        node_edge_starts.push(edge_acc);
    }
    let edge_count = r.u32()? as usize;
    let edge_bytes = r.take(edge_count * 4)?;
    let mut edge_code_points = Vec::with_capacity(edge_count);
    for n in 0..node_count {
        let start = node_edge_starts[n] as usize;
        let end = node_edge_starts[n + 1] as usize;
        let mut prev = 0u32;
        for i in start..end {
            let delta = u32::from_le_bytes(edge_bytes[i * 4..i * 4 + 4].try_into().unwrap());
            prev += delta;
            edge_code_points.push(prev);
        }
    }
    let trie = FlatTrie::new(node_values, node_edge_starts, edge_code_points);

    // 7. combining_classes
    let cc_count = r.u32()? as usize;
    let mut combining_classes = Vec::with_capacity(cc_count);
    for _ in 0..cc_count {
        combining_classes.push([r.u32()?, r.u32()?, r.u32()?]);
    }

    // 8. decimal_digit_zeros
    let ddz_count = r.u32()? as usize;
    let mut decimal_digit_zeros = Vec::with_capacity(ddz_count);
    for _ in 0..ddz_count {
        decimal_digit_zeros.push(r.u32()?);
    }

    // 9. numeric_ordering_element
    let numeric_ordering_element = r.element()?;

    // 10. han_ranges & han_ranks
    let hr_count = r.u32()? as usize;
    let mut han_ranges = Vec::with_capacity(hr_count);
    for _ in 0..hr_count {
        han_ranges.push([r.u32()?, r.u32()?, r.u32()?]);
    }
    let rank_count = r.u32()? as usize;
    let rank_bytes = r.take(rank_count * 4)?;
    let mut han_ranks = Vec::with_capacity(rank_count);
    for chunk in rank_bytes.chunks_exact(4) {
        han_ranks.push(u32::from_le_bytes(chunk.try_into().unwrap()));
    }
    let han_implicit_start = r.i64()?;
    let han_weight_step = r.i64()?;

    // 11. primary_reordering
    let starts_count = r.u32()? as usize;
    let mut starts = Vec::with_capacity(starts_count);
    for _ in 0..starts_count {
        starts.push(r.i64()?);
    }
    let codes_count = r.u32()? as usize;
    let mut codes = BTreeMap::new();
    for _ in 0..codes_count {
        let k = r.str()?;
        let v = r.u32()? as usize;
        codes.insert(k, v);
    }
    let trailing = r.i64()?;
    let primary_reordering = PrimaryReordering {
        starts,
        codes,
        trailing,
    };

    // 12. tailoring_index
    let tail_loc_count = r.u32()? as usize;
    let mut tailorings = BTreeMap::new();
    for _ in 0..tail_loc_count {
        let locale = r.str()?;
        let col_count = r.u32()? as usize;
        let mut inner = BTreeMap::new();
        for _ in 0..col_count {
            let col = r.str()?;
            let offset = r.u32()? as usize;
            let len = r.u32()? as usize;
            inner.insert(col, TailoringSource::Compressed { offset, len });
        }
        tailorings.insert(locale, inner);
    }

    Ok(Data {
        available,
        locales,
        elements,
        logical_resets,
        prefixes,
        trie,
        combining_classes,
        decimal_digit_zeros,
        numeric_ordering_element,
        han_ranges,
        han_ranks,
        han_implicit_start,
        han_weight_step,
        primary_reordering,
        tailorings,
        raw_tailorings,
        cache: Mutex::new(HashMap::new()),
    })
}

// Fallback JSON decoder for compatibility when raw JSON or zlib-JSON is supplied.
#[derive(Deserialize)]
struct JsonTrie {
    value: Option<usize>,
    #[serde(default)]
    next: BTreeMap<u32, JsonTrie>,
}

#[derive(Deserialize)]
struct JsonTailoring {
    rules: Vec<Vec<Value>>,
}

#[derive(Deserialize)]
struct JsonData {
    available: Vec<String>,
    locales: BTreeMap<String, Metadata>,
    elements: Vec<Vec<Element>>,
    logical_resets: BTreeMap<String, Element>,
    prefixes: Vec<Prefix>,
    trie: JsonTrie,
    combining_classes: Vec<[u32; 3]>,
    decimal_digit_zeros: Vec<u32>,
    numeric_ordering_element: Element,
    han_ranges: Vec<[u32; 3]>,
    han_ranks: Vec<u32>,
    han_implicit_start: i64,
    han_weight_step: i64,
    primary_reordering: PrimaryReordering,
    tailorings: BTreeMap<String, BTreeMap<String, JsonTailoring>>,
}

fn decode_json(raw: &'static [u8]) -> Result<Data, String> {
    let json: JsonData = if raw.first() == Some(&0x78) {
        let decompressed = miniz_oxide::inflate::decompress_to_vec_zlib(raw)
            .map_err(|error| format!("failed to decompress collation data: {error:?}"))?;
        serde_json::from_slice(&decompressed).map_err(|error| error.to_string())?
    } else {
        serde_json::from_slice(raw).map_err(|error| error.to_string())?
    };

    let mut offsets = Vec::with_capacity(json.elements.len() + 1);
    let mut items = Vec::new();
    offsets.push(0);
    for group in json.elements {
        for e in group {
            items.push(CompactElement {
                primary: u32::try_from(e[0]).map_err(|err| err.to_string())?,
                secondary: u16::try_from(e[1]).map_err(|err| err.to_string())?,
                tertiary: u16::try_from(e[2]).map_err(|err| err.to_string())?,
                flags: u8::try_from(e[4]).map_err(|err| err.to_string())?,
            });
        }
        offsets.push(items.len() as u32);
    }

    let mut node_values = Vec::new();
    let mut node_edge_starts = Vec::new();
    let mut edge_code_points = Vec::new();
    let mut queue = VecDeque::new();
    queue.push_back(&json.trie);
    node_edge_starts.push(0u32);
    while let Some(node) = queue.pop_front() {
        node_values.push(node.value.map_or(u32::MAX, |v| v as u32));
        for (&cp, child) in &node.next {
            edge_code_points.push(cp);
            queue.push_back(child);
        }
        node_edge_starts.push(edge_code_points.len() as u32);
    }

    let tailorings = json
        .tailorings
        .into_iter()
        .map(|(loc, cols)| {
            (
                loc,
                cols.into_iter()
                    .map(|(col, t)| (col, TailoringSource::Inline(t.rules)))
                    .collect(),
            )
        })
        .collect();

    Ok(Data {
        available: json.available,
        locales: json.locales,
        elements: FlatElements { offsets, items },
        logical_resets: json.logical_resets,
        prefixes: json.prefixes,
        trie: FlatTrie::new(node_values, node_edge_starts, edge_code_points),
        combining_classes: json.combining_classes,
        decimal_digit_zeros: json.decimal_digit_zeros,
        numeric_ordering_element: json.numeric_ordering_element,
        han_ranges: json.han_ranges,
        han_ranks: json.han_ranks,
        han_implicit_start: json.han_implicit_start,
        han_weight_step: json.han_weight_step,
        primary_reordering: json.primary_reordering,
        tailorings,
        raw_tailorings: &[],
        cache: Mutex::new(HashMap::new()),
    })
}

pub fn load() -> Result<&'static Data, Error> {
    static DATA: OnceLock<Result<Data, String>> = OnceLock::new();
    DATA.get_or_init(|| {
        let raw: &'static [u8] = include_bytes!(env!("FORMATJS_COLLATION_DATA"));
        let mut data = if raw.starts_with(b"FJCL\x01") {
            decode_binary(raw)?
        } else {
            decode_json(raw)?
        };
        formatjs_intl_locale::matcher::include_host_locale(&mut data.available);
        Ok(data)
    })
    .as_ref()
    .map_err(|error| Error::InvalidData(error.clone()))
}
