//! Static CLDR data from the existing Bazel collation pipeline. No locale registry:
//! this polyfill loads one compiled dataset, matching the TS package.
use crate::{Error, Sensitivity, compare::CompiledTailoring};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    sync::{Arc, Mutex, OnceLock},
};

pub type Element = [i64; 5];

enum ElementOffsets {
    U16(Box<[u16]>),
    U32(Box<[u32]>),
}

impl ElementOffsets {
    fn from_vec(offsets: Vec<u32>) -> Self {
        if offsets.last().copied().unwrap_or(0) <= u32::from(u16::MAX) {
            Self::U16(
                offsets
                    .into_iter()
                    .map(|v| v as u16)
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            )
        } else {
            Self::U32(offsets.into_boxed_slice())
        }
    }

    #[inline]
    fn range(&self, index: usize) -> (usize, usize) {
        match self {
            Self::U16(s) => (s[index] as usize, s[index + 1] as usize),
            Self::U32(s) => (s[index] as usize, s[index + 1] as usize),
        }
    }
}

pub struct FlatElements {
    offsets: ElementOffsets,
    primaries: Box<[u32]>,
    /// Index into `stf_palette` for each element's `(secondary, tertiary, flags)`.
    stf_indices: Box<[u16]>,
    stf_palette: Box<[(u16, u16, u8)]>,
}

impl FlatElements {
    fn from_parts(
        offsets: Vec<u32>,
        primaries: Box<[u32]>,
        secondaries: &[u16],
        tertiaries: &[u16],
        flags: &[u8],
    ) -> Self {
        let mut palette_map: HashMap<(u16, u16, u8), u16> = HashMap::with_capacity(512);
        let mut palette: Vec<(u16, u16, u8)> = Vec::with_capacity(512);
        let mut stf_indices = Vec::with_capacity(primaries.len());
        for i in 0..primaries.len() {
            let key = (secondaries[i], tertiaries[i], flags[i]);
            let idx = *palette_map.entry(key).or_insert_with(|| {
                let id = palette.len() as u16;
                palette.push(key);
                id
            });
            stf_indices.push(idx);
        }
        Self {
            offsets: ElementOffsets::from_vec(offsets),
            primaries,
            stf_indices: stf_indices.into_boxed_slice(),
            stf_palette: palette.into_boxed_slice(),
        }
    }

    #[inline]
    pub fn get(&self, index: usize) -> Vec<Element> {
        let (start, end) = self.offsets.range(index);
        (start..end)
            .map(|i| {
                let (sec, tert, flag) = self.stf_palette[self.stf_indices[i] as usize];
                [
                    i64::from(self.primaries[i]),
                    i64::from(sec),
                    i64::from(tert),
                    0,
                    i64::from(flag),
                ]
            })
            .collect()
    }
}

/// BFS-ordered flat trie where edge `i` leads directly to node `i + 1`.
pub struct FlatTrie {
    node_values: Box<[u16]>,
    node_edge_starts: Box<[u16]>,
    edge_code_points: Box<[u32]>,
    /// Direct child node index (0 = absent) for ASCII code points at root.
    root_ascii: [u16; 128],
}

impl FlatTrie {
    fn new(
        node_values: Box<[u16]>,
        node_edge_starts: Box<[u16]>,
        edge_code_points: Box<[u32]>,
    ) -> Self {
        let mut root_ascii = [0u16; 128];
        if node_edge_starts.len() >= 2 {
            let start = node_edge_starts[0] as usize;
            let end = node_edge_starts[1] as usize;
            for (pos, &cp) in edge_code_points[start..end].iter().enumerate() {
                if cp >= 128 {
                    break;
                }
                root_ascii[cp as usize] = (start + pos + 1) as u16;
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
        if value != u16::MAX {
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
            if value != u16::MAX {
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
    han_ranks: OnceLock<Box<[u32]>>,
    raw_han_ranks: &'static [u8],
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

fn decode_tailoring_stream(bytes: &[u8], mut f: impl FnMut(TailoringRule)) -> Result<(), String> {
    let mut r = Reader::new(bytes);
    let count = r.uvar()? as usize;
    for _ in 0..count {
        let tag = r.u8()?;
        let rule = match tag {
            0 => TailoringRule::SettingBackwards(false),
            1 => TailoringRule::SettingBackwards(true),
            2 => {
                let len = r.uvar()? as usize;
                let mut codes = Vec::with_capacity(len);
                for _ in 0..len {
                    codes.push(r.var_str()?);
                }
                TailoringRule::SettingReorder(codes)
            }
            3 => TailoringRule::SettingStrength(false),
            4 => TailoringRule::SettingStrength(true),
            5 => {
                let len = r.uvar()? as usize;
                let mut points = Vec::with_capacity(len);
                for _ in 0..len {
                    points.push(r.uvar()? as u32);
                }
                TailoringRule::SettingSuppressContractions(points)
            }
            6 => TailoringRule::SettingImport(r.var_str()?),
            7 => TailoringRule::Reset {
                value: r.var_str()?,
                before: None,
            },
            8 => {
                let before = usize::from(r.u8()?);
                TailoringRule::Reset {
                    value: r.var_str()?,
                    before: Some(before),
                }
            }
            10..=14 => TailoringRule::Relation {
                level: tag - 10,
                text: r.var_str()?,
                extension: String::new(),
                prefix: String::new(),
            },
            20..=24 => TailoringRule::Relation {
                level: tag - 20,
                text: r.var_str()?,
                extension: r.var_str()?,
                prefix: r.var_str()?,
            },
            other => return Err(format!("unknown tailoring rule tag: {other}")),
        };
        f(rule);
    }
    Ok(())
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
    pub fn han_ranks(&self) -> &[u32] {
        self.han_ranks
            .get_or_init(|| {
                if self.raw_han_ranks.is_empty() {
                    return Box::new([]);
                }
                let Ok(bytes) =
                    formatjs_intl_data::decompress_lzma1_up_to(self.raw_han_ranks, usize::MAX)
                else {
                    return Box::new([]);
                };
                let mut r = Reader::new(&bytes);
                let Ok(rank_count) = r.u32().map(|v| v as usize) else {
                    return Box::new([]);
                };
                let Ok(rank_bytes) = r.take(rank_count * 4) else {
                    return Box::new([]);
                };
                let mut ranks = Vec::with_capacity(rank_count);
                for chunk in rank_bytes.chunks_exact(4) {
                    ranks.push(u32::from_le_bytes(chunk.try_into().unwrap()));
                }
                ranks.into_boxed_slice()
            })
            .as_ref()
    }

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
                let Some(end) = offset.checked_add(*len) else {
                    return false;
                };
                let Ok(decompressed) =
                    formatjs_intl_data::decompress_lzma1_up_to(self.raw_tailorings, end)
                else {
                    return false;
                };
                let Some(slice) = decompressed.get(*offset..end) else {
                    return false;
                };
                decode_tailoring_stream(slice, f).is_ok()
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
    fn uvar(&mut self) -> Result<u64, String> {
        let mut val = 0u64;
        let mut shift = 0u32;
        loop {
            let b = self.u8()?;
            val |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Ok(val);
            }
            shift += 7;
            if shift >= 64 {
                return Err("varint overflow in collation binary".to_owned());
            }
        }
    }
    fn var_str(&mut self) -> Result<String, String> {
        let len = self.uvar()? as usize;
        let bytes = self.take(len)?;
        std::str::from_utf8(bytes)
            .map(str::to_owned)
            .map_err(|e| format!("invalid utf8 in collation binary: {e}"))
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
    if raw.len() < 21 || &raw[0..5] != b"FJCL\x04" {
        return Err("invalid collation binary header".to_owned());
    }
    let meta_len = u32::from_le_bytes(raw[5..9].try_into().unwrap()) as usize;
    let elem_len = u32::from_le_bytes(raw[9..13].try_into().unwrap()) as usize;
    let trie_len = u32::from_le_bytes(raw[13..17].try_into().unwrap()) as usize;
    let han_len = u32::from_le_bytes(raw[17..21].try_into().unwrap()) as usize;

    let meta_end = 21usize
        .checked_add(meta_len)
        .filter(|&end| end <= raw.len())
        .ok_or_else(|| "collation binary meta truncated".to_owned())?;
    let elem_end = meta_end
        .checked_add(elem_len)
        .filter(|&end| end <= raw.len())
        .ok_or_else(|| "collation binary elements truncated".to_owned())?;
    let trie_end = elem_end
        .checked_add(trie_len)
        .filter(|&end| end <= raw.len())
        .ok_or_else(|| "collation binary trie truncated".to_owned())?;
    let han_end = trie_end
        .checked_add(han_len)
        .filter(|&end| end <= raw.len())
        .ok_or_else(|| "collation binary han_ranks truncated".to_owned())?;

    let raw_han_ranks = &raw[trie_end..han_end];
    let raw_tailorings = &raw[han_end..];

    // Section 1: metadata + small tables + tailoring index (decompressed and dropped before large sections)
    let (
        available,
        locales,
        logical_resets,
        prefixes,
        combining_classes,
        decimal_digit_zeros,
        numeric_ordering_element,
        han_ranges,
        han_implicit_start,
        han_weight_step,
        primary_reordering,
        tailorings,
    ) = {
        let meta_bytes = formatjs_intl_data::decompress_lzma1_up_to(&raw[21..meta_end], usize::MAX)
            .map_err(|e| format!("failed to decompress collation meta section: {e}"))?;
        let mut r = Reader::new(&meta_bytes);

        let available = r.str_vec()?;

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

        let reset_count = r.u32()? as usize;
        let mut logical_resets = BTreeMap::new();
        for _ in 0..reset_count {
            let k = r.str()?;
            let v = r.element()?;
            logical_resets.insert(k, v);
        }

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

        let cc_count = r.u32()? as usize;
        let mut combining_classes = Vec::with_capacity(cc_count);
        for _ in 0..cc_count {
            combining_classes.push([r.u32()?, r.u32()?, r.u32()?]);
        }

        let ddz_count = r.u32()? as usize;
        let mut decimal_digit_zeros = Vec::with_capacity(ddz_count);
        for _ in 0..ddz_count {
            decimal_digit_zeros.push(r.u32()?);
        }

        let numeric_ordering_element = r.element()?;

        let hr_count = r.u32()? as usize;
        let mut han_ranges = Vec::with_capacity(hr_count);
        for _ in 0..hr_count {
            han_ranges.push([r.u32()?, r.u32()?, r.u32()?]);
        }
        let han_implicit_start = r.i64()?;
        let han_weight_step = r.i64()?;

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

        (
            available,
            locales,
            logical_resets,
            prefixes,
            combining_classes,
            decimal_digit_zeros,
            numeric_ordering_element,
            han_ranges,
            han_implicit_start,
            han_weight_step,
            primary_reordering,
            tailorings,
        )
    };

    // Section 2: flat elements (columnar SoA, temp buffer dropped immediately)
    let elements = {
        let elem_bytes =
            formatjs_intl_data::decompress_lzma1_up_to(&raw[meta_end..elem_end], usize::MAX)
                .map_err(|e| format!("failed to decompress collation elements section: {e}"))?;
        let mut r = Reader::new(&elem_bytes);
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
        let mut primaries = Vec::with_capacity(elem_count);
        for chunk in primaries_bytes.chunks_exact(4) {
            primaries.push(u32::from_le_bytes(chunk.try_into().unwrap()));
        }
        let mut palette_map: HashMap<(u16, u16, u8), u16> = HashMap::with_capacity(512);
        let mut palette: Vec<(u16, u16, u8)> = Vec::with_capacity(512);
        let mut stf_indices = Vec::with_capacity(elem_count);
        for ((sec_b, tert_b), &flag) in secondaries_bytes
            .chunks_exact(2)
            .zip(tertiaries_bytes.chunks_exact(2))
            .zip(flags_bytes.iter())
        {
            let key = (
                u16::from_le_bytes(sec_b.try_into().unwrap()),
                u16::from_le_bytes(tert_b.try_into().unwrap()),
                flag,
            );
            let idx = *palette_map.entry(key).or_insert_with(|| {
                let id = palette.len() as u16;
                palette.push(key);
                id
            });
            stf_indices.push(idx);
        }
        FlatElements {
            offsets: ElementOffsets::from_vec(offsets),
            primaries: primaries.into_boxed_slice(),
            stf_indices: stf_indices.into_boxed_slice(),
            stf_palette: palette.into_boxed_slice(),
        }
    };

    // Section 3: flat BFS trie (temp buffer dropped immediately)
    let trie = {
        let trie_bytes =
            formatjs_intl_data::decompress_lzma1_up_to(&raw[elem_end..trie_end], usize::MAX)
                .map_err(|e| format!("failed to decompress collation trie section: {e}"))?;
        let mut r = Reader::new(&trie_bytes);
        let node_count = r.u32()? as usize;
        let node_vals_bytes = r.take(node_count * 2)?;
        let mut node_values = Vec::with_capacity(node_count);
        for chunk in node_vals_bytes.chunks_exact(2) {
            node_values.push(u16::from_le_bytes(chunk.try_into().unwrap()));
        }
        let mut node_edge_starts = Vec::with_capacity(node_count + 1);
        let mut edge_acc = 0u32;
        node_edge_starts.push(0u16);
        for _ in 0..node_count {
            edge_acc += r.uvar()? as u32;
            node_edge_starts.push(
                u16::try_from(edge_acc)
                    .map_err(|_| "trie edge count exceeds u16::MAX".to_owned())?,
            );
        }
        let edge_count = r.u32()? as usize;
        let mut edge_code_points = Vec::with_capacity(edge_count);
        for n in 0..node_count {
            let start = node_edge_starts[n] as usize;
            let end = node_edge_starts[n + 1] as usize;
            let mut prev = 0u32;
            for _ in start..end {
                prev += r.uvar()? as u32;
                edge_code_points.push(prev);
            }
        }
        FlatTrie::new(
            node_values.into_boxed_slice(),
            node_edge_starts.into_boxed_slice(),
            edge_code_points.into_boxed_slice(),
        )
    };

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
        han_ranks: OnceLock::new(),
        raw_han_ranks,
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
    let mut primaries = Vec::new();
    let mut secondaries = Vec::new();
    let mut tertiaries = Vec::new();
    let mut flags = Vec::new();
    offsets.push(0);
    for group in json.elements {
        for e in group {
            primaries.push(u32::try_from(e[0]).map_err(|err| err.to_string())?);
            secondaries.push(u16::try_from(e[1]).map_err(|err| err.to_string())?);
            tertiaries.push(u16::try_from(e[2]).map_err(|err| err.to_string())?);
            flags.push(u8::try_from(e[4]).map_err(|err| err.to_string())?);
        }
        offsets.push(primaries.len() as u32);
    }

    let mut node_values = Vec::new();
    let mut node_edge_starts = Vec::new();
    let mut edge_code_points = Vec::new();
    let mut queue = VecDeque::new();
    queue.push_back(&json.trie);
    node_edge_starts.push(0u16);
    while let Some(node) = queue.pop_front() {
        node_values.push(match node.value {
            Some(v) => u16::try_from(v).map_err(|err| err.to_string())?,
            None => u16::MAX,
        });
        for (&cp, child) in &node.next {
            edge_code_points.push(cp);
            queue.push_back(child);
        }
        node_edge_starts
            .push(u16::try_from(edge_code_points.len()).map_err(|err| err.to_string())?);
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
        elements: FlatElements::from_parts(
            offsets,
            primaries.into_boxed_slice(),
            &secondaries,
            &tertiaries,
            &flags,
        ),
        logical_resets: json.logical_resets,
        prefixes: json.prefixes,
        trie: FlatTrie::new(
            node_values.into_boxed_slice(),
            node_edge_starts.into_boxed_slice(),
            edge_code_points.into_boxed_slice(),
        ),
        combining_classes: json.combining_classes,
        decimal_digit_zeros: json.decimal_digit_zeros,
        numeric_ordering_element: json.numeric_ordering_element,
        han_ranges: json.han_ranges,
        han_ranks: OnceLock::from(json.han_ranks.into_boxed_slice()),
        raw_han_ranks: &[],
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
        let mut data = if raw.starts_with(b"FJCL\x04") {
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
