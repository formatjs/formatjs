use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    env, fs,
};

type Element = [i64; 5];

#[derive(Deserialize)]
struct RawTrie {
    value: Option<usize>,
    #[serde(default)]
    next: BTreeMap<u32, RawTrie>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPrefix {
    prefix: Vec<u32>,
    code_points: Vec<u32>,
    elements: Vec<Element>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawMetadata {
    co: Vec<String>,
    kn: Vec<String>,
    kf: Vec<String>,
    search_kf: Vec<String>,
    default_collation: Option<String>,
    sensitivity: String,
    ignore_punctuation: bool,
    search_ignore_punctuation: bool,
}

#[derive(Deserialize)]
struct RawTailoring {
    rules: Vec<Vec<Value>>,
}

#[derive(Deserialize)]
struct RawPrimaryReordering {
    starts: Vec<i64>,
    codes: BTreeMap<String, usize>,
    trailing: i64,
}

#[derive(Deserialize)]
struct RawData {
    available: Vec<String>,
    locales: BTreeMap<String, RawMetadata>,
    elements: Vec<Vec<Element>>,
    logical_resets: BTreeMap<String, Element>,
    prefixes: Vec<RawPrefix>,
    trie: RawTrie,
    combining_classes: Vec<[u32; 3]>,
    decimal_digit_zeros: Vec<u32>,
    numeric_ordering_element: Element,
    han_ranges: Vec<[u32; 3]>,
    han_ranks: Vec<u32>,
    han_implicit_start: i64,
    han_weight_step: i64,
    primary_reordering: RawPrimaryReordering,
    tailorings: BTreeMap<String, BTreeMap<String, RawTailoring>>,
}

struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    fn new() -> Self {
        Self { buf: Vec::new() }
    }
    fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }
    fn uvar(&mut self, mut v: u64) {
        while v >= 0x80 {
            self.buf.push(((v as u8) & 0x7f) | 0x80);
            v >>= 7;
        }
        self.buf.push(v as u8);
    }
    fn var_str(&mut self, s: &str) {
        self.uvar(s.len() as u64);
        self.buf.extend_from_slice(s.as_bytes());
    }
    fn bool(&mut self, v: bool) {
        self.u8(u8::from(v));
    }
    fn u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn i64(&mut self, v: i64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }
    fn str(&mut self, s: &str) {
        self.u32(u32::try_from(s.len()).expect("string too long"));
        self.buf.extend_from_slice(s.as_bytes());
    }
    fn str_vec(&mut self, items: &[String]) {
        self.u32(u32::try_from(items.len()).expect("vec too long"));
        for s in items {
            self.str(s);
        }
    }
    fn element(&mut self, e: Element) {
        for v in e {
            self.i64(v);
        }
    }
}

fn sensitivity_tag(s: &str) -> u8 {
    match s {
        "base" => 0,
        "accent" => 1,
        "case" => 2,
        "variant" => 3,
        other => panic!("unknown sensitivity: {other}"),
    }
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

fn encode_tailoring_rules(rules: &[Vec<Value>]) -> Vec<u8> {
    let mut body = Writer::new();
    let mut count = 0u64;
    for rule in rules {
        let text = |idx: usize| rule.get(idx).and_then(Value::as_str).unwrap_or("");
        match text(0) {
            "setting" => match text(1) {
                "backwards" => {
                    body.u8(if text(2) == "2" { 1 } else { 0 });
                    count += 1;
                }
                "reorder" => {
                    body.u8(2);
                    let codes: Vec<&str> = rule
                        .get(2)
                        .and_then(Value::as_array)
                        .map(|arr| arr.iter().filter_map(Value::as_str).collect())
                        .unwrap_or_default();
                    body.uvar(codes.len() as u64);
                    for code in codes {
                        body.var_str(code);
                    }
                    count += 1;
                }
                "strength" => {
                    body.u8(if text(2) == "3" { 4 } else { 3 });
                    count += 1;
                }
                "suppressContractions" => {
                    body.u8(5);
                    let points: Vec<u32> = rule
                        .get(2)
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .filter_map(Value::as_u64)
                                .map(|p| p as u32)
                                .collect()
                        })
                        .unwrap_or_default();
                    body.uvar(points.len() as u64);
                    for point in points {
                        body.uvar(u64::from(point));
                    }
                    count += 1;
                }
                "import" => {
                    body.u8(6);
                    body.var_str(text(2));
                    count += 1;
                }
                _ => {}
            },
            "reset" => {
                let value = text(1);
                if let Some(before) = rule.get(2).and_then(Value::as_u64) {
                    body.u8(8);
                    body.u8(u8::try_from(before).expect("reset before overflow"));
                    body.var_str(value);
                } else {
                    body.u8(7);
                    body.var_str(value);
                }
                count += 1;
            }
            "relation" => {
                let level = parse_level(text(1));
                let target = text(2);
                let extension = text(3);
                let prefix = text(4);
                if extension.is_empty() && prefix.is_empty() {
                    body.u8(10 + level);
                    body.var_str(target);
                } else {
                    body.u8(20 + level);
                    body.var_str(target);
                    body.var_str(extension);
                    body.var_str(prefix);
                }
                count += 1;
            }
            _ => {}
        }
    }
    let mut out = Writer::new();
    out.uvar(count);
    out.buf.extend_from_slice(&body.buf);
    out.buf
}

fn main() {
    let mut args = env::args().skip(1);
    let input = args
        .next()
        .expect("usage: compile_data <input.json> <output.bin>");
    let output = args
        .next()
        .expect("usage: compile_data <input.json> <output.bin>");

    let raw_bytes = fs::read(&input).expect("failed to read input collation_data.json");
    let data: RawData =
        serde_json::from_slice(&raw_bytes).expect("failed to parse collation_data.json");

    // Binary-encode and deduplicate each tailoring's rules, then pack unique
    // streams sorted by size ascending into one LZMA1-compressed blob so small
    // tailorings sit at the front for fast early-stop decompression while large
    // CJK tailorings share a single LZMA1 dictionary.
    let mut unique_tailorings: Vec<Vec<u8>> = Vec::new();
    let mut dedup: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut tailoring_ids: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for (locale, collations) in &data.tailorings {
        let mut inner = BTreeMap::new();
        for (collation, tailoring) in collations {
            let encoded = encode_tailoring_rules(&tailoring.rules);
            let id = if let Some(&existing) = dedup.get(&encoded) {
                existing
            } else {
                let id = unique_tailorings.len();
                dedup.insert(encoded.clone(), id);
                unique_tailorings.push(encoded);
                id
            };
            inner.insert(collation.clone(), id);
        }
        tailoring_ids.insert(locale.clone(), inner);
    }
    let mut order: Vec<usize> = (0..unique_tailorings.len()).collect();
    order.sort_by(|&a, &b| {
        unique_tailorings[a]
            .len()
            .cmp(&unique_tailorings[b].len())
            .then_with(|| unique_tailorings[a].cmp(&unique_tailorings[b]))
    });
    let mut id_to_span: Vec<(u32, u32)> = vec![(0, 0); unique_tailorings.len()];
    let mut tailoring_raw: Vec<u8> = Vec::new();
    for id in order {
        let bytes = &unique_tailorings[id];
        let offset = u32::try_from(tailoring_raw.len()).expect("tailoring section overflow");
        let len = u32::try_from(bytes.len()).expect("tailoring blob too large");
        tailoring_raw.extend_from_slice(bytes);
        id_to_span[id] = (offset, len);
    }
    let mut tailoring_index: BTreeMap<String, BTreeMap<String, (u32, u32)>> = BTreeMap::new();
    for (locale, collations) in tailoring_ids {
        let inner = collations
            .into_iter()
            .map(|(collation, id)| (collation, id_to_span[id]))
            .collect();
        tailoring_index.insert(locale, inner);
    }
    let tailoring_blobs = formatjs_intl_data_build::compress_lzma1(&tailoring_raw);

    // Flatten the trie in BFS order so child node index = edge_index + 1.
    let mut node_values: Vec<u16> = Vec::new();
    let mut node_edge_lens: Vec<u32> = Vec::new();
    let mut edge_code_points: Vec<u32> = Vec::new();
    let mut queue: VecDeque<&RawTrie> = VecDeque::new();
    queue.push_back(&data.trie);
    while let Some(node) = queue.pop_front() {
        let val = match node.value {
            Some(v) => {
                let v = u16::try_from(v).expect("trie value overflow");
                assert!(v != u16::MAX, "trie value collides with sentinel");
                v
            }
            None => u16::MAX,
        };
        node_values.push(val);
        node_edge_lens.push(u32::try_from(node.next.len()).expect("edge count overflow"));
        for (&cp, child) in &node.next {
            edge_code_points.push(cp);
            queue.push_back(child);
        }
    }
    assert!(
        edge_code_points.len() <= usize::from(u16::MAX),
        "trie edge count exceeds u16::MAX"
    );

    // Flatten elements into columnar arrays for compact storage and fast decode.
    let mut group_lens: Vec<u8> = Vec::with_capacity(data.elements.len());
    let mut primaries: Vec<u32> = Vec::new();
    let mut secondaries: Vec<u16> = Vec::new();
    let mut tertiaries: Vec<u16> = Vec::new();
    let mut flags: Vec<u8> = Vec::new();
    for group in &data.elements {
        group_lens.push(u8::try_from(group.len()).expect("element group len > 255"));
        for &e in group {
            assert_eq!(e[3], 0, "expected quaternary weight 0, got {}", e[3]);
            primaries.push(u32::try_from(e[0]).expect("primary weight out of u32 range"));
            secondaries.push(u16::try_from(e[1]).expect("secondary weight out of u16 range"));
            tertiaries.push(u16::try_from(e[2]).expect("tertiary weight out of u16 range"));
            flags.push(u8::try_from(e[4]).expect("flags out of u8 range"));
        }
    }

    // Section 1: metadata + small tables + tailoring index
    let mut meta_w = Writer::new();
    meta_w.str_vec(&data.available);
    meta_w.u32(u32::try_from(data.locales.len()).expect("locales overflow"));
    for (tag, meta) in &data.locales {
        meta_w.str(tag);
        meta_w.str_vec(&meta.co);
        meta_w.str_vec(&meta.kn);
        meta_w.str_vec(&meta.kf);
        meta_w.str_vec(&meta.search_kf);
        match &meta.default_collation {
            Some(c) => {
                meta_w.bool(true);
                meta_w.str(c);
            }
            None => meta_w.bool(false),
        }
        meta_w.u8(sensitivity_tag(&meta.sensitivity));
        meta_w.bool(meta.ignore_punctuation);
        meta_w.bool(meta.search_ignore_punctuation);
    }
    meta_w.u32(u32::try_from(data.logical_resets.len()).expect("logical_resets overflow"));
    for (k, &v) in &data.logical_resets {
        meta_w.str(k);
        meta_w.element(v);
    }
    meta_w.u32(u32::try_from(data.prefixes.len()).expect("prefixes overflow"));
    for p in &data.prefixes {
        meta_w.u32(u32::try_from(p.prefix.len()).expect("prefix len overflow"));
        for &cp in &p.prefix {
            meta_w.u32(cp);
        }
        meta_w.u32(u32::try_from(p.code_points.len()).expect("code_points len overflow"));
        for &cp in &p.code_points {
            meta_w.u32(cp);
        }
        meta_w.u32(u32::try_from(p.elements.len()).expect("prefix elements len overflow"));
        for &e in &p.elements {
            meta_w.element(e);
        }
    }
    meta_w.u32(u32::try_from(data.combining_classes.len()).expect("combining_classes overflow"));
    for &[a, b, c] in &data.combining_classes {
        meta_w.u32(a);
        meta_w.u32(b);
        meta_w.u32(c);
    }
    meta_w
        .u32(u32::try_from(data.decimal_digit_zeros.len()).expect("decimal_digit_zeros overflow"));
    for &z in &data.decimal_digit_zeros {
        meta_w.u32(z);
    }
    meta_w.element(data.numeric_ordering_element);
    meta_w.u32(u32::try_from(data.han_ranges.len()).expect("han_ranges overflow"));
    for &[a, b, c] in &data.han_ranges {
        meta_w.u32(a);
        meta_w.u32(b);
        meta_w.u32(c);
    }
    meta_w.i64(data.han_implicit_start);
    meta_w.i64(data.han_weight_step);
    meta_w.u32(u32::try_from(data.primary_reordering.starts.len()).expect("starts overflow"));
    for &s in &data.primary_reordering.starts {
        meta_w.i64(s);
    }
    meta_w.u32(u32::try_from(data.primary_reordering.codes.len()).expect("codes overflow"));
    for (k, &v) in &data.primary_reordering.codes {
        meta_w.str(k);
        meta_w.u32(u32::try_from(v).expect("code index overflow"));
    }
    meta_w.i64(data.primary_reordering.trailing);
    meta_w.u32(u32::try_from(tailoring_index.len()).expect("tailoring locales overflow"));
    for (locale, collations) in &tailoring_index {
        meta_w.str(locale);
        meta_w.u32(u32::try_from(collations.len()).expect("tailoring collations overflow"));
        for (collation, &(offset, len)) in collations {
            meta_w.str(collation);
            meta_w.u32(offset);
            meta_w.u32(len);
        }
    }

    // Section 2: flat elements (columnar)
    let mut elem_w = Writer::new();
    elem_w.u32(u32::try_from(group_lens.len()).expect("element groups overflow"));
    elem_w.buf.extend_from_slice(&group_lens);
    elem_w.u32(u32::try_from(primaries.len()).expect("elements overflow"));
    for &p in &primaries {
        elem_w.u32(p);
    }
    for &s in &secondaries {
        elem_w.u16(s);
    }
    for &t in &tertiaries {
        elem_w.u16(t);
    }
    elem_w.buf.extend_from_slice(&flags);

    // Section 3: flat BFS trie
    let mut trie_w = Writer::new();
    trie_w.u32(u32::try_from(node_values.len()).expect("trie nodes overflow"));
    for &v in &node_values {
        trie_w.u16(v);
    }
    for &len in &node_edge_lens {
        trie_w.uvar(u64::from(len));
    }
    trie_w.u32(u32::try_from(edge_code_points.len()).expect("trie edges overflow"));
    let mut edge_pos = 0usize;
    for &len in &node_edge_lens {
        let len = len as usize;
        let mut prev = 0u32;
        for &cp in &edge_code_points[edge_pos..edge_pos + len] {
            trie_w.uvar(u64::from(cp - prev));
            prev = cp;
        }
        edge_pos += len;
    }

    // Section 4: han_ranks (lazy-loaded on first Han implicit weight lookup)
    let mut han_w = Writer::new();
    han_w.u32(u32::try_from(data.han_ranks.len()).expect("han_ranks overflow"));
    for &r in &data.han_ranks {
        han_w.u32(r);
    }

    let meta_compressed = formatjs_intl_data_build::compress_lzma1(&meta_w.buf);
    let elem_compressed = formatjs_intl_data_build::compress_lzma1(&elem_w.buf);
    let trie_compressed = formatjs_intl_data_build::compress_lzma1(&trie_w.buf);
    let han_compressed = formatjs_intl_data_build::compress_lzma1(&han_w.buf);

    let mut out = Vec::with_capacity(
        21 + meta_compressed.len()
            + elem_compressed.len()
            + trie_compressed.len()
            + han_compressed.len()
            + tailoring_blobs.len(),
    );
    out.extend_from_slice(b"FJCL");
    out.push(4);
    for section in [
        &meta_compressed,
        &elem_compressed,
        &trie_compressed,
        &han_compressed,
    ] {
        out.extend_from_slice(
            &u32::try_from(section.len())
                .expect("section overflow")
                .to_le_bytes(),
        );
    }
    out.extend_from_slice(&meta_compressed);
    out.extend_from_slice(&elem_compressed);
    out.extend_from_slice(&trie_compressed);
    out.extend_from_slice(&han_compressed);
    out.extend_from_slice(&tailoring_blobs);

    fs::write(&output, &out).expect("failed to write output collation_data.bin");
}
