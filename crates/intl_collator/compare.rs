//! UCA level comparisons with the existing CLDR FractionalUCA/LDML profile.
use crate::{
    CaseFirst, Collator, Sensitivity,
    data::{Data, Element, PrimaryReordering, TailoringRule},
};
use icu_normalizer::DecomposingNormalizer;
use std::{
    cmp::Ordering,
    collections::{BTreeSet, HashMap},
    sync::Arc,
};
const VARIABLE: i64 = 1;
const NUMERIC_PAYLOAD: i64 = 2;
const MERGE_SEPARATOR: i64 = 8;
const CASE_OVERRIDE: i64 = 64;
const SCALED_PRIMARY: i64 = 128;
const CASE_SHIFT: u32 = 4;
const PRIMARY_SCALE: i64 = 0x2000;
const REORDERING_STRIDE: i64 = 0x100000000 * PRIMARY_SCALE;
const NO_NEXT: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct TailoredElement {
    primary: i64,
    secondary: i32,
    tertiary: i16,
    quaternary: i8,
    flags: u8,
}

impl TailoredElement {
    #[inline]
    fn from_element(e: Element) -> Self {
        debug_assert!(i16::try_from(e[2]).is_ok());
        debug_assert!(i8::try_from(e[3]).is_ok());
        debug_assert!(u8::try_from(e[4]).is_ok());
        Self {
            primary: e[0],
            secondary: e[1] as i32,
            tertiary: e[2] as i16,
            quaternary: e[3] as i8,
            flags: e[4] as u8,
        }
    }

    #[inline]
    fn to_element(self) -> Element {
        [
            self.primary,
            i64::from(self.secondary),
            i64::from(self.tertiary),
            i64::from(self.quaternary),
            i64::from(self.flags),
        ]
    }
}

#[derive(Clone, Copy)]
struct FlatEntry {
    prefix_start: u32,
    points_tail_start: u32,
    elem_start: u32,
    prefix_len: u16,
    points_tail_len: u16,
    elem_len: u16,
}

#[derive(Clone, Copy)]
struct BuilderSingle {
    primary: i64,
    key: u32,
    style: u16,
}

type SingleStyle = (i32, i16, i8, u8);

enum SingleStyleIdx {
    U8(Box<[u8]>),
    U16(Box<[u16]>),
}

impl Default for SingleStyleIdx {
    fn default() -> Self {
        Self::U8(Box::new([]))
    }
}

impl SingleStyleIdx {
    #[inline]
    fn get(&self, index: usize) -> usize {
        match self {
            Self::U8(s) => s[index] as usize,
            Self::U16(s) => s[index] as usize,
        }
    }
}

enum MatchedElements<'a> {
    Single(TailoredElement),
    Slice(&'a [TailoredElement]),
}

struct MatchedEntry<'a> {
    prefix_len: usize,
    points_len: usize,
    elements: MatchedElements<'a>,
}

enum ResolvedElements<'a> {
    Single(Element),
    Data(usize),
    Prefix(&'a [Element]),
    Tailored(MatchedElements<'a>),
}

impl<'a> ResolvedElements<'a> {
    #[inline]
    fn push_into(self, data: &Data, out: &mut Vec<Element>) {
        match self {
            Self::Single(element) => out.push(element),
            Self::Data(index) => data.elements.push_into(index, out),
            Self::Prefix(elements) => out.extend_from_slice(elements),
            Self::Tailored(MatchedElements::Single(e)) => out.push(e.to_element()),
            Self::Tailored(MatchedElements::Slice(s)) => {
                out.extend(s.iter().map(|e| e.to_element()));
            }
        }
    }
}

#[derive(Default)]
pub struct CompiledTailoring {
    /// Fast compact table for single-codepoint, single-element rules with no
    /// prefix or contractions (the vast majority of large tailorings like zh pinyin).
    single_keys: Box<[u32]>,
    single_primaries: Box<[i64]>,
    single_style_idx: SingleStyleIdx,
    single_styles: Box<[SingleStyle]>,
    keys: Box<[u32]>,
    entry_offsets: Box<[u32]>,
    entries: Box<[FlatEntry]>,
    code_points: Box<[u32]>,
    elements: Box<[TailoredElement]>,
    suppressed: Box<[u32]>,
    backwards_secondary: bool,
    reordering: Option<Box<[usize]>>,
    tertiary_strength: Option<bool>,
}

impl CompiledTailoring {
    fn match_at(&self, input: &[u32], start: usize, context: &[u32]) -> Option<MatchedEntry<'_>> {
        let first = input[start];
        if let Ok(idx) = self.single_keys.binary_search(&first) {
            let (secondary, tertiary, quaternary, flags) =
                self.single_styles[self.single_style_idx.get(idx)];
            return Some(MatchedEntry {
                prefix_len: 0,
                points_len: 1,
                elements: MatchedElements::Single(TailoredElement {
                    primary: self.single_primaries[idx],
                    secondary,
                    tertiary,
                    quaternary,
                    flags,
                }),
            });
        }
        let key_idx = self.keys.binary_search(&first).ok()?;
        let lo = self.entry_offsets[key_idx] as usize;
        let hi = self.entry_offsets[key_idx + 1] as usize;
        let tail = &input[start + 1..];
        let mut best: Option<MatchedEntry<'_>> = None;
        for entry in &self.entries[lo..hi] {
            let prefix_len = entry.prefix_len as usize;
            let prefix = &self.code_points
                [entry.prefix_start as usize..entry.prefix_start as usize + prefix_len];
            let tail_len = entry.points_tail_len as usize;
            let points_tail = &self.code_points
                [entry.points_tail_start as usize..entry.points_tail_start as usize + tail_len];
            if context.ends_with(prefix) && tail.starts_with(points_tail) {
                let points_len = 1 + tail_len;
                let better = best
                    .as_ref()
                    .is_none_or(|b| (prefix_len, points_len) >= (b.prefix_len, b.points_len));
                if better {
                    let elem_start = entry.elem_start as usize;
                    let elem_len = entry.elem_len as usize;
                    best = Some(MatchedEntry {
                        prefix_len,
                        points_len,
                        elements: MatchedElements::Slice(
                            &self.elements[elem_start..elem_start + elem_len],
                        ),
                    });
                }
            }
        }
        best
    }

    #[inline]
    fn is_suppressed(&self, point: u32) -> bool {
        self.suppressed.binary_search(&point).is_ok()
    }
}

#[derive(Default)]
struct TailoringBuilder {
    /// Fast path for single-codepoint, single-element rules with no prefix/contraction.
    single_index: HashMap<u32, u32>,
    single_entries: Vec<BuilderSingle>,
    single_styles: Vec<SingleStyle>,
    buckets: HashMap<u32, (u32, u32)>,
    entries: Vec<FlatEntry>,
    next: Vec<u32>,
    code_points: Vec<u32>,
    elements: Vec<TailoredElement>,
    suppressed: BTreeSet<u32>,
    backwards_secondary: bool,
    reordering: Option<Vec<usize>>,
    tertiary_strength: Option<bool>,
}

impl TailoringBuilder {
    #[inline]
    fn intern_single_style(&mut self, elem: TailoredElement) -> Option<u16> {
        let style = (elem.secondary, elem.tertiary, elem.quaternary, elem.flags);
        if let Some(pos) = self.single_styles.iter().position(|&s| s == style) {
            return Some(pos as u16);
        }
        let id = u16::try_from(self.single_styles.len()).ok()?;
        self.single_styles.push(style);
        Some(id)
    }

    #[inline]
    fn expand_single(&self, entry: BuilderSingle) -> TailoredElement {
        let (secondary, tertiary, quaternary, flags) = self.single_styles[entry.style as usize];
        TailoredElement {
            primary: entry.primary,
            secondary,
            tertiary,
            quaternary,
            flags,
        }
    }

    fn push_multi_entry(
        &mut self,
        first: u32,
        prefix: &[u32],
        points_tail: &[u32],
        weights: &[TailoredElement],
    ) {
        let prefix_start = self.code_points.len() as u32;
        self.code_points.extend_from_slice(prefix);
        let points_tail_start = self.code_points.len() as u32;
        self.code_points.extend_from_slice(points_tail);
        let elem_start = self.elements.len() as u32;
        self.elements.extend_from_slice(weights);
        let idx = self.entries.len() as u32;
        self.entries.push(FlatEntry {
            prefix_start,
            points_tail_start,
            elem_start,
            prefix_len: prefix.len() as u16,
            points_tail_len: points_tail.len() as u16,
            elem_len: weights.len() as u16,
        });
        self.next.push(NO_NEXT);
        match self.buckets.entry(first) {
            std::collections::hash_map::Entry::Vacant(v) => {
                v.insert((idx, idx));
            }
            std::collections::hash_map::Entry::Occupied(mut o) => {
                let (_, last) = o.get_mut();
                self.next[*last as usize] = idx;
                *last = idx;
            }
        }
    }

    fn push_entry(&mut self, prefix: &[u32], points: &[u32], weights: &[Element]) {
        let Some(&first) = points.first() else {
            return;
        };
        if prefix.is_empty()
            && points.len() == 1
            && weights.len() == 1
            && !self.buckets.contains_key(&first)
        {
            let elem = TailoredElement::from_element(weights[0]);
            if let Some(style) = self.intern_single_style(elem) {
                let single = BuilderSingle {
                    primary: elem.primary,
                    key: first,
                    style,
                };
                if let Some(&slot) = self.single_index.get(&first) {
                    self.single_entries[slot as usize] = single;
                } else {
                    let slot = self.single_entries.len() as u32;
                    self.single_entries.push(single);
                    self.single_index.insert(first, slot);
                }
                return;
            }
        }
        if let Some(slot) = self.single_index.remove(&first) {
            let old = std::mem::replace(
                &mut self.single_entries[slot as usize],
                BuilderSingle {
                    primary: 0,
                    key: u32::MAX,
                    style: 0,
                },
            );
            let elem = self.expand_single(old);
            self.push_multi_entry(old.key, &[], &[], &[elem]);
        }
        let tailored: Vec<TailoredElement> = weights
            .iter()
            .copied()
            .map(TailoredElement::from_element)
            .collect();
        self.push_multi_entry(first, prefix, &points[1..], &tailored);
    }

    fn suppress_point(&mut self, point: u32) {
        self.suppressed.insert(point);
        let Some(&(first_idx, _)) = self.buckets.get(&point) else {
            return;
        };
        let mut new_head = NO_NEXT;
        let mut new_tail = NO_NEXT;
        let mut cur = first_idx;
        while cur != NO_NEXT {
            let nxt = self.next[cur as usize];
            let entry = self.entries[cur as usize];
            if entry.prefix_len == 0 && entry.points_tail_len == 0 {
                self.next[cur as usize] = NO_NEXT;
                if new_head == NO_NEXT {
                    new_head = cur;
                    new_tail = cur;
                } else {
                    self.next[new_tail as usize] = cur;
                    new_tail = cur;
                }
            }
            cur = nxt;
        }
        if new_head == NO_NEXT {
            self.buckets.remove(&point);
        } else {
            self.buckets.insert(point, (new_head, new_tail));
        }
    }

    fn match_at(&self, input: &[u32], start: usize, context: &[u32]) -> Option<MatchedEntry<'_>> {
        let first = input[start];
        if let Some(&slot) = self.single_index.get(&first) {
            return Some(MatchedEntry {
                prefix_len: 0,
                points_len: 1,
                elements: MatchedElements::Single(
                    self.expand_single(self.single_entries[slot as usize]),
                ),
            });
        }
        let &(mut cur, _) = self.buckets.get(&first)?;
        let tail = &input[start + 1..];
        let mut best: Option<MatchedEntry<'_>> = None;
        while cur != NO_NEXT {
            let entry = &self.entries[cur as usize];
            let prefix_len = entry.prefix_len as usize;
            let prefix = &self.code_points
                [entry.prefix_start as usize..entry.prefix_start as usize + prefix_len];
            let tail_len = entry.points_tail_len as usize;
            let points_tail = &self.code_points
                [entry.points_tail_start as usize..entry.points_tail_start as usize + tail_len];
            if context.ends_with(prefix) && tail.starts_with(points_tail) {
                let points_len = 1 + tail_len;
                let better = best
                    .as_ref()
                    .is_none_or(|b| (prefix_len, points_len) >= (b.prefix_len, b.points_len));
                if better {
                    let elem_start = entry.elem_start as usize;
                    let elem_len = entry.elem_len as usize;
                    best = Some(MatchedEntry {
                        prefix_len,
                        points_len,
                        elements: MatchedElements::Slice(
                            &self.elements[elem_start..elem_start + elem_len],
                        ),
                    });
                }
            }
            cur = self.next[cur as usize];
        }
        best
    }

    fn freeze(mut self) -> CompiledTailoring {
        // Release the lookup hash map before sorting/allocating frozen tables to minimize peak RSS.
        drop(self.single_index);
        self.single_entries.retain(|e| e.key != u32::MAX);

        let mut sorted: Vec<(u32, u32)> = self
            .buckets
            .into_iter()
            .map(|(cp, (head, _))| (cp, head))
            .collect();
        sorted.sort_unstable_by_key(|&(cp, _)| cp);

        let mut multi_keys = 0usize;
        for &(cp, head) in &sorted {
            let e = self.entries[head as usize];
            if self.next[head as usize] == NO_NEXT
                && e.prefix_len == 0
                && e.points_tail_len == 0
                && e.elem_len == 1
            {
                let elem = self.elements[e.elem_start as usize];
                let style = (elem.secondary, elem.tertiary, elem.quaternary, elem.flags);
                let style_id =
                    if let Some(pos) = self.single_styles.iter().position(|&s| s == style) {
                        Some(pos as u16)
                    } else if let Ok(id) = u16::try_from(self.single_styles.len()) {
                        self.single_styles.push(style);
                        Some(id)
                    } else {
                        None
                    };
                if let Some(style_id) = style_id {
                    self.single_entries.push(BuilderSingle {
                        primary: elem.primary,
                        key: cp,
                        style: style_id,
                    });
                } else {
                    multi_keys += 1;
                }
            } else {
                multi_keys += 1;
            }
        }

        self.single_entries.sort_unstable_by_key(|e| e.key);
        let single_len = self.single_entries.len();
        let mut single_keys = Vec::with_capacity(single_len);
        let mut single_primaries = Vec::with_capacity(single_len);
        let single_style_idx = if self.single_styles.len() <= 256 {
            let mut idx = Vec::with_capacity(single_len);
            for e in self.single_entries {
                single_keys.push(e.key);
                single_primaries.push(e.primary);
                idx.push(e.style as u8);
            }
            SingleStyleIdx::U8(idx.into_boxed_slice())
        } else {
            let mut idx = Vec::with_capacity(single_len);
            for e in self.single_entries {
                single_keys.push(e.key);
                single_primaries.push(e.primary);
                idx.push(e.style);
            }
            SingleStyleIdx::U16(idx.into_boxed_slice())
        };

        let mut keys = Vec::with_capacity(multi_keys);
        let mut entry_offsets = Vec::with_capacity(multi_keys + 1);
        let mut entries = Vec::new();
        let mut code_points = Vec::new();
        let mut elements = Vec::new();

        for (cp, mut cur) in sorted {
            let first_e = self.entries[cur as usize];
            if self.next[cur as usize] == NO_NEXT
                && first_e.prefix_len == 0
                && first_e.points_tail_len == 0
                && first_e.elem_len == 1
                && single_keys.binary_search(&cp).is_ok()
            {
                continue;
            }
            keys.push(cp);
            entry_offsets.push(entries.len() as u32);
            while cur != NO_NEXT {
                let e = self.entries[cur as usize];
                let prefix_start = code_points.len() as u32;
                code_points.extend_from_slice(
                    &self.code_points
                        [e.prefix_start as usize..e.prefix_start as usize + e.prefix_len as usize],
                );
                let points_tail_start = code_points.len() as u32;
                code_points.extend_from_slice(
                    &self.code_points[e.points_tail_start as usize
                        ..e.points_tail_start as usize + e.points_tail_len as usize],
                );
                let elem_start = elements.len() as u32;
                elements.extend_from_slice(
                    &self.elements
                        [e.elem_start as usize..e.elem_start as usize + e.elem_len as usize],
                );
                entries.push(FlatEntry {
                    prefix_start,
                    points_tail_start,
                    elem_start,
                    prefix_len: e.prefix_len,
                    points_tail_len: e.points_tail_len,
                    elem_len: e.elem_len,
                });
                cur = self.next[cur as usize];
            }
        }
        entry_offsets.push(entries.len() as u32);

        CompiledTailoring {
            single_keys: single_keys.into_boxed_slice(),
            single_primaries: single_primaries.into_boxed_slice(),
            single_style_idx,
            single_styles: self.single_styles.into_boxed_slice(),
            keys: keys.into_boxed_slice(),
            entry_offsets: entry_offsets.into_boxed_slice(),
            entries: entries.into_boxed_slice(),
            code_points: code_points.into_boxed_slice(),
            elements: elements.into_boxed_slice(),
            suppressed: self
                .suppressed
                .into_iter()
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            backwards_secondary: self.backwards_secondary,
            reordering: self.reordering.map(Vec::into_boxed_slice),
            tertiary_strength: self.tertiary_strength,
        }
    }
}

#[derive(Clone, Copy)]
enum TailoringLookup<'a> {
    Compiled(&'a CompiledTailoring),
    Builder(&'a TailoringBuilder),
}

impl<'a> TailoringLookup<'a> {
    fn match_at(self, input: &[u32], start: usize, context: &[u32]) -> Option<MatchedEntry<'a>> {
        match self {
            Self::Compiled(t) => t.match_at(input, start, context),
            Self::Builder(b) => b.match_at(input, start, context),
        }
    }

    fn is_suppressed(self, point: u32) -> bool {
        match self {
            Self::Compiled(t) => t.is_suppressed(point),
            Self::Builder(b) => b.suppressed.contains(&point),
        }
    }
}

// LDML inserts omitted core groups first and expands "others" in root order.
// https://www.unicode.org/reports/tr35/tr35-collation.html#Script_Reordering
fn compile_reordering(data: &PrimaryReordering, codes: &[String]) -> Vec<usize> {
    let mut explicit = BTreeSet::new();
    let groups: Vec<_> = codes
        .iter()
        .map(String::as_str)
        .filter_map(|code| match code {
            "others" | "Zzzz" => Some(None),
            _ => data
                .codes
                .get(code)
                .copied()
                .filter(|code| explicit.insert(*code))
                .map(Some),
        })
        .collect();
    let mut ranks = vec![0; data.starts.len()];
    let mut rank = 1;
    for code in ["space", "punct", "symbol", "currency", "digit"] {
        if let Some(&group) = data.codes.get(code)
            && explicit.insert(group)
        {
            ranks[group] = rank;
            rank += 1;
        }
    }
    let mut placed_others = false;
    for group in groups.into_iter().chain([None]) {
        if let Some(group) = group {
            ranks[group] = rank;
            rank += 1;
        } else if !placed_others {
            for (other, value) in ranks.iter_mut().enumerate() {
                if !explicit.contains(&other) {
                    *value = rank;
                    rank += 1;
                }
            }
            placed_others = true;
        }
    }
    ranks
}

fn reorder_primary(data: &PrimaryReordering, weight: i64, ranks: &[usize]) -> i64 {
    // The field separator and the trailing block have fixed positions.
    let primary = weight.div_euclid(PRIMARY_SCALE);
    if primary < data.starts[0] {
        return weight;
    }
    if primary >= data.trailing {
        return (ranks.len() as i64 + 1) * REORDERING_STRIDE + weight;
    }
    let group = data.starts.partition_point(|&start| start <= primary) - 1;
    ranks[group] as i64 * REORDERING_STRIDE + weight
}
fn nfd(input: &str) -> String {
    DecomposingNormalizer::new_nfd()
        .normalize(input)
        .into_owned()
}
fn root_at<'a>(
    data: &'a Data,
    input: &[u32],
    start: usize,
    tailored: Option<MatchedEntry<'a>>,
    suppress_root_context: bool,
    context: &[u32],
) -> (ResolvedElements<'a>, usize) {
    // Context-sensitive mappings precede root longest-match contractions.
    // https://www.unicode.org/reports/tr10/#Contextual_Sensitive_Mappings
    // https://www.unicode.org/reports/tr10/#Contractions
    let mut prefix = None;
    if !suppress_root_context && !context.is_empty() {
        for entry in &data.prefixes {
            if context.ends_with(&entry.prefix)
                && input[start..].starts_with(&entry.code_points)
                && prefix.is_none_or(|best: &crate::data::Prefix| {
                    (entry.prefix.len(), entry.code_points.len())
                        > (best.prefix.len(), best.code_points.len())
                })
            {
                prefix = Some(entry);
            }
        }
    }
    // Prefer longer context, then a longer target. Tailoring wins exact ties.
    // https://www.unicode.org/reports/tr35/tr35-collation.html#Context-Sensitive_Mappings
    if let Some(entry) = tailored.as_ref().filter(|entry| {
        entry.prefix_len != 0
            && prefix.is_none_or(|root| {
                (entry.prefix_len, entry.points_len) >= (root.prefix.len(), root.code_points.len())
            })
    }) {
        let points_len = entry.points_len;
        let entry = tailored.unwrap();
        return (ResolvedElements::Tailored(entry.elements), points_len);
    }
    if let Some(entry) = prefix {
        return (
            ResolvedElements::Prefix(&entry.elements),
            entry.code_points.len(),
        );
    }
    let end = if suppress_root_context {
        start + 1
    } else {
        input.len()
    };
    let matched = data.trie.longest_match(&input[start..end]);
    if let Some(entry) =
        tailored.filter(|entry| matched.is_none_or(|(_, length)| entry.points_len >= length))
    {
        return (ResolvedElements::Tailored(entry.elements), entry.points_len);
    }
    matched
        .map(|(index, length)| (ResolvedElements::Data(index), length))
        // UTS #10 §10.1.1–3 puts lone surrogates in the unassigned group.
        // CLDR radical-stroke weights share the Han group with explicit entries.
        // https://www.unicode.org/reports/tr10/#Implicit_Weights
        .unwrap_or_else(|| {
            let point = input[start];
            let range = data.han_ranges.partition_point(|bounds| bounds[0] <= point);
            let primary = if range != 0 && point < data.han_ranges[range - 1][1] {
                let [begin, _, offset] = data.han_ranges[range - 1];
                let rank = data.han_ranks()[(offset + point - begin) as usize];
                data.han_implicit_start + i64::from(rank) * data.han_weight_step
            } else {
                data.primary_reordering.starts[data.primary_reordering.codes["unassigned"]]
                    + i64::from(point)
                    + 1
            };
            (ResolvedElements::Single([primary, 5, 5, 0, 0]), 1)
        })
}
fn combining_class(data: &Data, point: u32) -> u32 {
    if point < 0x300 {
        return 0;
    }
    let index = data
        .combining_classes
        .partition_point(|range| range[0] <= point);
    index
        .checked_sub(1)
        .map(|i| data.combining_classes[i])
        .filter(|range| point <= range[1])
        .map_or(0, |range| range[2])
}

fn lookup_elements<'a>(
    data: &'a Data,
    input: &[u32],
    start: usize,
    tailoring: Option<TailoringLookup<'a>>,
    context: &[u32],
) -> (ResolvedElements<'a>, usize) {
    // match_at keeps the last equal mapping, matching LDML override order.
    // https://www.unicode.org/reports/tr35/tr35-collation.html#Context_Before
    let tailored = tailoring.and_then(|rules| rules.match_at(input, start, context));
    let suppressed = tailoring.is_some_and(|rules| rules.is_suppressed(input[start]));
    root_at(data, input, start, tailored, suppressed, context)
}

fn append_collation_elements(
    data: &Data,
    result: &mut Vec<Element>,
    input: &[u32],
    tailoring: Option<TailoringLookup<'_>>,
    numeric: bool,
) {
    let mut run_ends = Vec::new();
    let mut start = 0;
    while start < input.len() {
        if numeric && let Some(digit) = decimal_digit(input[start], &data.decimal_digit_zeros) {
            start = append_numeric_run(data, result, input, start, digit);
            continue;
        }
        let context = &input[..start];
        let (mut matched, length) = lookup_elements(data, input, start, tailoring, context);
        let mut end = start + length;
        // UCA S2.1.1–3 extends a match across lower combining classes.
        // Retain the original prefix context and emit skipped marks after the match.
        // https://www.unicode.org/reports/tr10/#S2.1.1
        let first_class = if end + 1 < input.len() {
            combining_class(data, input[end])
        } else {
            0
        };
        if first_class != 0 {
            let mut probe = input[start..end].to_vec();
            let first_skipped = end;
            let mut consumed = Vec::new();
            let mut blocking = first_class;
            let mut index = end + 1;
            while index < input.len() {
                let point = input[index];
                let class = combining_class(data, point);
                if class == 0 {
                    break;
                }
                if blocking < class {
                    probe.push(point);
                    let (next, length) = lookup_elements(data, &probe, 0, tailoring, context);
                    if length == probe.len() {
                        matched = next;
                        consumed.push(index);
                        index += 1;
                        end = index;
                        continue;
                    }
                    probe.pop();
                }
                blocking = class;
                // Skip equal-class runs once even when several lookaheads overlap.
                if let Some(&known_end) = run_ends.get(index).filter(|&&next| next > index) {
                    index = known_end;
                } else {
                    let mut next = index + 1;
                    while next < input.len() && combining_class(data, input[next]) == class {
                        next += 1;
                    }
                    if next > index + 1 {
                        if run_ends.len() < next {
                            run_ends.resize(next, 0);
                        }
                        run_ends[index..next].fill(next);
                    }
                    index = next;
                }
            }
            matched.push_into(data, result);
            if !consumed.is_empty() {
                let mut skipped = Vec::new();
                let mut unmatched_start = first_skipped;
                for index in consumed {
                    skipped.extend_from_slice(&input[unmatched_start..index]);
                    unmatched_start = index + 1;
                }
                append_collation_elements(data, result, &skipped, tailoring, false);
            }
        } else {
            matched.push_into(data, result);
        }
        start = end;
    }
}

fn elements(
    data: &Data,
    input: &[u32],
    tailoring: Option<TailoringLookup<'_>>,
    numeric: bool,
) -> Vec<Element> {
    let mut result = Vec::with_capacity(input.len());
    append_collation_elements(data, &mut result, input, tailoring, numeric);
    result
}

struct PendingRelation {
    level: u8,
    text: String,
    extension: String,
    prefix: String,
}

struct RelationGroupState {
    anchor: Vec<Element>,
    seen: [i64; 4],
    previous: Vec<Element>,
    secondary_anchor: Option<Vec<Element>>,
    before: Option<usize>,
    totals: [i64; 5],
}

impl RelationGroupState {
    fn new(
        data: &Data,
        tailoring: &TailoringBuilder,
        reset_value: &str,
        before: Option<usize>,
        totals: [i64; 5],
    ) -> Option<Self> {
        // https://www.unicode.org/reports/tr35/tr35-collation.html#Logical_Reset_Positions
        let mut anchor = if let Some(element) = data.logical_resets.get(reset_value) {
            vec![*element]
        } else {
            elements(
                data,
                &nfd(reset_value).chars().map(u32::from).collect::<Vec<_>>(),
                Some(TailoringLookup::Builder(tailoring)),
                false,
            )
        };
        if anchor.is_empty() {
            return None;
        }
        // Tailoring adjusts the tertiary value independently of the root case bits.
        // https://www.unicode.org/reports/tr35/tr35-collation.html#Case_Parameters
        for element in &mut anchor {
            element[2] = tertiary_weight(element);
            element[4] |= CASE_OVERRIDE;
        }
        let previous = anchor.clone();
        Some(Self {
            anchor,
            seen: [0; 4],
            previous,
            secondary_anchor: None,
            before,
            totals,
        })
    }

    fn apply_relation(
        &mut self,
        data: &Data,
        tailoring: &mut TailoringBuilder,
        level: usize,
        text: &str,
        prefix: &str,
        extension: &str,
    ) {
        if level < 4 {
            self.seen[level] += 1;
            // LDML resets/relations modify the last non-zero CE at this strength.
            // Secondary relations stay within the most recent primary group.
            // https://www.unicode.org/reports/tr35/tr35-collation.html#Orderings
            // https://github.com/unicode-org/cldr/blob/acd6d88ae493633240e19a87a721076a8a75c310/docs/ldml/tr35-collation.md#L765-L775
            let source = match level {
                2 | 3 => &self.previous,
                1 => self.secondary_anchor.as_ref().unwrap_or(&self.anchor),
                _ => &self.anchor,
            };
            let index = source
                .iter()
                .rposition(|element| element[..=level].iter().any(|weight| *weight != 0));
            let mut element = index.map(|index| source[index]).unwrap_or([0; 5]);
            let offset = if self.before == Some(level + 1)
                && (level != 1 || self.secondary_anchor.is_none())
            {
                self.seen[level] - self.totals[level] - 1
            } else {
                self.seen[level]
            };
            if level == 0 {
                element[0] = primary_weight(&element) + offset;
                element[4] |= SCALED_PRIMARY;
            } else {
                element[level] += offset;
            }
            let mut current: Vec<_> = source.iter().take(index.unwrap_or(0)).copied().collect();
            current.push(element);
            self.previous = current;
            if level == 0 {
                self.secondary_anchor = Some(self.previous.clone());
                self.seen[1] = 0;
            }
        }
        let points = nfd(text).chars().map(u32::from).collect::<Vec<_>>();
        if !points.is_empty() {
            let mut weights = tailored_case_elements(data, &points, &self.previous);
            // Appended extension CEs retain their original case weights.
            // https://www.unicode.org/reports/tr35/tr35-collation.html#Expansions
            if !extension.is_empty() {
                let ext: Vec<_> = nfd(extension).chars().map(u32::from).collect();
                weights.extend(elements(
                    data,
                    &ext,
                    Some(TailoringLookup::Builder(tailoring)),
                    false,
                ));
            }
            let prefix_pts: Vec<_> = if prefix.is_empty() {
                Vec::new()
            } else {
                nfd(prefix).chars().map(u32::from).collect()
            };
            tailoring.push_entry(&prefix_pts, &points, &weights);
        }
    }
}

fn relation_group(
    data: &Data,
    tailoring: &mut TailoringBuilder,
    reset_value: &str,
    before: Option<usize>,
    relations: &[PendingRelation],
) {
    if relations.is_empty() {
        return;
    }
    let mut totals = [0i64; 5];
    for rule in relations {
        totals[rule.level as usize] += 1;
    }
    let Some(mut state) = RelationGroupState::new(data, tailoring, reset_value, before, totals)
    else {
        return;
    };
    for rule in relations {
        state.apply_relation(
            data,
            tailoring,
            rule.level as usize,
            &rule.text,
            &rule.prefix,
            &rule.extension,
        );
    }
}

// LDML distributes root case bits across tailored primary CEs.
// https://www.unicode.org/reports/tr35/tr35-collation.html#Case_Parameters
fn tailored_case_elements(data: &Data, points: &[u32], tailored: &[Element]) -> Vec<Element> {
    // Fast path for single implicit code points (e.g. CJK Unified Ideographs in zh pinyin):
    // implicit weights always have primary != 0 and case == 0, so we avoid inflating
    // `han_ranks` just to read a guaranteed zero case bit.
    if points.len() == 1 && data.trie.longest_match(points).is_none() {
        return tailored
            .iter()
            .map(|&element| {
                let mut element = element;
                if element[0] != 0 {
                    element[4] = (element[4] & !(3 << CASE_SHIFT)) | CASE_OVERRIDE;
                }
                element
            })
            .collect();
    }
    let root_cases: Vec<_> = elements(data, points, None, false)
        .iter()
        .filter(|element| element[0] != 0)
        .map(element_case)
        .collect();
    let primary_count = tailored.iter().filter(|element| element[0] != 0).count();
    let mut index = 0;
    tailored
        .iter()
        .map(|&element| {
            let mut element = element;
            if element[0] != 0 {
                let mut weight = root_cases.get(index).copied().unwrap_or(0);
                if index + 1 == primary_count
                    && root_cases
                        .iter()
                        .skip(index + 1)
                        .any(|&value| value != weight)
                {
                    weight = 1;
                }
                element[4] =
                    (element[4] & !(3 << CASE_SHIFT)) | CASE_OVERRIDE | (weight << CASE_SHIFT);
                index += 1;
            }
            element
        })
        .collect()
}
fn find_tailoring_locale<'a>(data: &Data, mut locale: &'a str, collation: &str) -> &'a str {
    while locale != "root" && !data.has_tailoring(locale, collation) {
        locale = locale.rsplit_once('-').map_or("root", |(parent, _)| parent);
    }
    locale
}

enum ActiveReset {
    None,
    Streaming(Option<RelationGroupState>),
    Buffered {
        value: String,
        before: usize,
        relations: Vec<PendingRelation>,
    },
}

impl ActiveReset {
    fn flush(&mut self, data: &Data, tailoring: &mut TailoringBuilder) {
        if let Self::Buffered {
            value,
            before,
            relations,
        } = std::mem::replace(self, Self::None)
        {
            relation_group(data, tailoring, &value, Some(before), &relations);
        }
    }
}

fn apply_tailoring(
    data: &Data,
    locale: &str,
    collation: &str,
    tailoring: &mut TailoringBuilder,
    active: &mut BTreeSet<String>,
) {
    let key = format!("{locale}|{collation}");
    if !active.insert(key.clone()) {
        return;
    }
    let mut reset = ActiveReset::None;
    data.for_each_tailoring_rule(locale, collation, |rule| match rule {
        TailoringRule::SettingBackwards(val) => {
            reset.flush(data, tailoring);
            tailoring.backwards_secondary = val;
        }
        TailoringRule::SettingReorder(codes) => {
            reset.flush(data, tailoring);
            tailoring.reordering = Some(compile_reordering(&data.primary_reordering, &codes));
        }
        TailoringRule::SettingStrength(val) => {
            reset.flush(data, tailoring);
            tailoring.tertiary_strength = Some(val);
        }
        TailoringRule::SettingSuppressContractions(points) => {
            reset.flush(data, tailoring);
            // Suppression removes existing contexts. Later rules can add new ones.
            // https://www.unicode.org/reports/tr35/tr35-collation.html#Special_Purpose_Commands
            for point in points {
                tailoring.suppress_point(point);
            }
        }
        TailoringRule::SettingImport(tag) => {
            reset.flush(data, tailoring);
            // Apply the imported rules to the current mappings.
            // https://www.unicode.org/reports/tr35/tr35-collation.html#Special_Purpose_Commands
            let (imp_locale, imp_collation) =
                tag.rsplit_once("-u-co-").unwrap_or((&tag, "standard"));
            let imp_locale = if imp_locale == "und" {
                "root"
            } else {
                imp_locale
            };
            let source = find_tailoring_locale(data, imp_locale, imp_collation);
            apply_tailoring(data, source, imp_collation, tailoring, active);
        }
        TailoringRule::Reset { value, before } => {
            reset.flush(data, tailoring);
            reset = match before {
                None => ActiveReset::Streaming(RelationGroupState::new(
                    data, tailoring, &value, None, [0; 5],
                )),
                Some(before) => ActiveReset::Buffered {
                    value,
                    before,
                    relations: Vec::new(),
                },
            };
        }
        TailoringRule::Relation {
            level,
            text,
            extension,
            prefix,
        } => match &mut reset {
            ActiveReset::None => {}
            ActiveReset::Streaming(Some(state)) => {
                state.apply_relation(data, tailoring, level as usize, &text, &prefix, &extension);
            }
            ActiveReset::Streaming(None) => {}
            ActiveReset::Buffered { relations, .. } => {
                relations.push(PendingRelation {
                    level,
                    text,
                    extension,
                    prefix,
                });
            }
        },
        TailoringRule::Other => {
            reset.flush(data, tailoring);
        }
    });
    reset.flush(data, tailoring);
    active.remove(&key);
}

pub fn tailoring(data: &Data, locale: &str, collation: &str) -> Arc<CompiledTailoring> {
    let locale = find_tailoring_locale(data, locale, collation);
    let key = format!("{locale}|{collation}");
    if let Some(cached) = {
        data.cache
            .lock()
            .expect("collation cache poisoned")
            .get(&key)
            .cloned()
    } {
        return cached;
    }
    let mut builder = TailoringBuilder::default();
    apply_tailoring(data, locale, collation, &mut builder, &mut BTreeSet::new());
    let compiled = builder.freeze();
    let mut cache = data.cache.lock().expect("collation cache poisoned");
    cache
        .entry(key)
        .or_insert_with(|| Arc::new(compiled))
        .clone()
}

fn nfd_points(input: &[u16]) -> Vec<u32> {
    let normalizer = DecomposingNormalizer::new_nfd();
    let mut result = Vec::with_capacity(input.len());
    let mut chunk = String::new();
    // ICU text APIs accept Unicode scalar strings. Split around lone surrogates
    // so normalization/casing never replaces or merges their original code units.
    for value in char::decode_utf16(input.iter().copied()) {
        match value {
            Ok(value) => chunk.push(value),
            Err(error) => {
                if !chunk.is_empty() {
                    result.extend(normalizer.normalize(&chunk).chars().map(u32::from));
                    chunk.clear();
                }
                result.push(u32::from(error.unpaired_surrogate()));
            }
        }
    }
    if !chunk.is_empty() {
        result.extend(normalizer.normalize(&chunk).chars().map(u32::from));
    }
    result
}

enum PreparedPoints {
    Stack([u32; 64], usize),
    Heap(Vec<u32>),
}

impl PreparedPoints {
    #[inline]
    fn from_utf16(input: &[u16]) -> Self {
        if input.iter().all(|&c| c < 0x80) {
            if input.len() <= 64 {
                let mut buf = [0u32; 64];
                for (dst, &src) in buf.iter_mut().zip(input.iter()) {
                    *dst = u32::from(src);
                }
                return Self::Stack(buf, input.len());
            }
            return Self::Heap(input.iter().map(|&c| u32::from(c)).collect());
        }
        Self::Heap(nfd_points(input))
    }

    #[inline]
    fn as_slice(&self) -> &[u32] {
        match self {
            Self::Stack(buf, len) => &buf[..*len],
            Self::Heap(vec) => vec.as_slice(),
        }
    }
}
// LDML backwards 2 reverses secondary weights within each U+FFFE segment.
// https://www.unicode.org/reports/tr35/tr35-collation.html#Setting_Options
// https://www.unicode.org/reports/tr10/#Backward_Accents
fn backwards_secondary_weights(elements: &[Element]) -> Vec<i64> {
    let mut weights = Vec::new();
    for (index, segment) in elements
        .split(|element| element[4] & MERGE_SEPARATOR != 0)
        .enumerate()
    {
        if index != 0 {
            weights.push(0);
        }
        weights.extend(
            segment
                .iter()
                .rev()
                .map(|element| comparison_weight(element, 1))
                .filter(|weight| *weight != 0),
        );
    }
    weights
}

// UTS #10 §4 suppresses primary-ignorable elements after a shifted variable.
// ignorePunctuation also omits the variable's shifted quaternary weight.
// https://www.unicode.org/reports/tr10/#Variable_Weighting
fn omit_variable_weights(elements: &mut Vec<Element>) {
    let mut after_variable = false;
    elements.retain(|element| {
        if element[0] != 0 {
            after_variable = element[4] & VARIABLE != 0;
        }
        !after_variable
    });
}

fn prepared(model: &Collator, left: &[u32], right: &[u32]) -> Ordering {
    let numeric = model.resolved.numeric;
    let lookup = Some(TailoringLookup::Compiled(&model.tailoring));
    let mut left = elements(model.data, left, lookup, numeric);
    let mut right = elements(model.data, right, lookup, numeric);
    if model.resolved.ignore_punctuation {
        omit_variable_weights(&mut left);
        omit_variable_weights(&mut right);
    }
    let levels: &[usize] = match model.resolved.sensitivity {
        Sensitivity::Base => &[0],
        Sensitivity::Accent => &[0, 1],
        Sensitivity::Case => &[0, 2],
        Sensitivity::Variant if model.tailoring.tertiary_strength == Some(true) => &[0, 1, 2],
        Sensitivity::Variant => &[0, 1, 2, 3],
    };
    // Compare level by level after applying variable weighting.
    // https://www.unicode.org/reports/tr10/#Multi_Level_Comparison
    for &level in levels {
        if level == 1 && model.tailoring.backwards_secondary {
            let result =
                backwards_secondary_weights(&left).cmp(&backwards_secondary_weights(&right));
            if result != Ordering::Equal {
                return result;
            }
            continue;
        }
        let weight_of = |element: &Element| match level {
            2 => tertiary_comparison_weight(
                element,
                model.resolved.sensitivity,
                model.resolved.case_first,
            ),
            _ => {
                let weight = comparison_weight(element, level);
                if level == 0
                    && element[4] & NUMERIC_PAYLOAD == 0
                    && let Some(ranks) = &model.tailoring.reordering
                {
                    reorder_primary(&model.data.primary_reordering, weight, ranks)
                } else {
                    weight
                }
            }
        };
        let mut left_iter = left.iter().map(weight_of).filter(|&w| w != 0);
        let mut right_iter = right.iter().map(weight_of).filter(|&w| w != 0);
        loop {
            match (left_iter.next(), right_iter.next()) {
                (Some(l), Some(r)) => {
                    let result = l.cmp(&r);
                    if result != Ordering::Equal {
                        return result;
                    }
                }
                (Some(l), None) => {
                    let result = l.cmp(&0);
                    if result != Ordering::Equal {
                        return result;
                    }
                }
                (None, Some(r)) => {
                    let result = 0.cmp(&r);
                    if result != Ordering::Equal {
                        return result;
                    }
                }
                (None, None) => break,
            }
        }
    }
    Ordering::Equal
}
fn decimal_digit(point: u32, zeros: &[u32]) -> Option<u32> {
    if point < 0x80 {
        return (0x30..=0x39).contains(&point).then(|| point - 0x30);
    }
    let index = zeros.partition_point(|&zero| zero <= point);
    let digit = point - zeros[index.checked_sub(1)?];
    (digit < 10).then_some(digit)
}

// ECMA-402 §10.1.1 enables LDML kn. Digit runs compare at primary strength.
// https://tc39.es/ecma402/#sec-initializecollator
// https://www.unicode.org/reports/tr35/tr35-collation.html#Setting_Options
fn append_numeric_run(
    data: &Data,
    elements: &mut Vec<Element>,
    points: &[u32],
    mut index: usize,
    mut digit: u32,
) -> usize {
    let mut digits = Vec::new();
    loop {
        if digit != 0 || !digits.is_empty() {
            digits.push(digit);
        }
        index += 1;
        let Some(next) = points
            .get(index)
            .and_then(|&point| decimal_digit(point, &data.decimal_digit_zeros))
        else {
            break;
        };
        digit = next;
    }
    elements.push(data.numeric_ordering_element);
    // Reserve zero for ignorable weights. A zero run has no significant digits.
    elements.push([digits.len() as i64 + 1, 0, 0, 0, NUMERIC_PAYLOAD]);
    elements.extend(
        digits
            .into_iter()
            .map(|digit| [i64::from(digit) + 1, 0, 0, 0, NUMERIC_PAYLOAD]),
    );
    index
}

fn element_case(element: &Element) -> i64 {
    if element[4] & CASE_OVERRIDE != 0 {
        return (element[4] >> CASE_SHIFT) & 3;
    }
    // FractionalUCA stores root case bits in the first tertiary byte.
    // https://www.unicode.org/reports/tr35/tr35-collation.html#Case_Parameters
    let mut tertiary = element[2];
    while tertiary > 0xff {
        tertiary >>= 8;
    }
    tertiary >> 6
}

fn tertiary_weight(element: &Element) -> i64 {
    let weight = element[2];
    if element[4] & CASE_OVERRIDE != 0 {
        return weight;
    }
    let mut first_byte = weight;
    let mut scale = 1;
    while first_byte > 0xff {
        first_byte >>= 8;
        scale <<= 8;
    }
    weight - (first_byte & 0xc0) * scale
}

fn case_weight(element: &Element, case_first: CaseFirst) -> i64 {
    let bits = element_case(element);
    if case_first == CaseFirst::Upper {
        3 - bits
    } else {
        1 + bits
    }
}

// LDML Case Parameters combine case and tertiary weights for caseFirst.
// https://www.unicode.org/reports/tr35/tr35-collation.html#Case_Parameters
fn tertiary_comparison_weight(
    element: &Element,
    sensitivity: Sensitivity,
    case_first: CaseFirst,
) -> i64 {
    if sensitivity == Sensitivity::Case {
        return if element[0] == 0 {
            0
        } else {
            case_weight(element, case_first)
        };
    }
    let tertiary = tertiary_weight(element);
    if case_first == CaseFirst::False || tertiary == 0 {
        return tertiary;
    }
    // Pure tertiary CEs stay above primary and secondary CEs in either order.
    let order = if element[0] == 0 && element[1] == 0 {
        4
    } else {
        case_weight(element, case_first)
    };
    (order << 32) + tertiary
}

fn comparison_weight(element: &Element, level: usize) -> i64 {
    if level != 0 || element[4] & NUMERIC_PAYLOAD != 0 {
        return element[level];
    }
    primary_weight(element)
}

fn primary_weight(element: &Element) -> i64 {
    let mut weight = element[0];
    if element[4] & SCALED_PRIMARY != 0 {
        return weight;
    }
    // Align FractionalUCA bytes, then leave space between root weights for rules.
    // https://www.unicode.org/reports/tr35/tr35-collation.html#Orderings
    while weight > 0 && weight < 0x1000000 {
        weight *= 0x100;
    }
    weight * PRIMARY_SCALE
}

pub fn compare(model: &Collator, left: &[u16], right: &[u16]) -> i8 {
    if left == right {
        return 0;
    }
    // Normalize before tailoring. Sensitivity selects levels after matching.
    // https://tc39.es/ecma402/#sec-collator-comparestrings
    let prepared_left = PreparedPoints::from_utf16(left);
    let prepared_right = PreparedPoints::from_utf16(right);
    match prepared(model, prepared_left.as_slice(), prepared_right.as_slice()) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}
