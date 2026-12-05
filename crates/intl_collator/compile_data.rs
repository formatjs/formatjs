use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, VecDeque},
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

    // Compress each tailoring's rules individually into the tailoring blobs section.
    let mut tailoring_blobs: Vec<u8> = Vec::new();
    let mut tailoring_index: BTreeMap<String, BTreeMap<String, (u32, u32)>> = BTreeMap::new();
    for (locale, collations) in &data.tailorings {
        let mut inner = BTreeMap::new();
        for (collation, tailoring) in collations {
            let json_bytes =
                serde_json::to_vec(&tailoring.rules).expect("failed to serialize tailoring rules");
            let compressed = miniz_oxide::deflate::compress_to_vec_zlib(&json_bytes, 9);
            let offset = u32::try_from(tailoring_blobs.len()).expect("tailoring section overflow");
            let len = u32::try_from(compressed.len()).expect("tailoring blob too large");
            tailoring_blobs.extend_from_slice(&compressed);
            inner.insert(collation.clone(), (offset, len));
        }
        tailoring_index.insert(locale.clone(), inner);
    }

    // Flatten the trie in BFS order so child node index = edge_index + 1.
    let mut node_values: Vec<u32> = Vec::new();
    let mut node_edge_lens: Vec<u32> = Vec::new();
    let mut edge_code_points: Vec<u32> = Vec::new();
    let mut queue: VecDeque<&RawTrie> = VecDeque::new();
    queue.push_back(&data.trie);
    while let Some(node) = queue.pop_front() {
        let val = match node.value {
            Some(v) => {
                let v = u32::try_from(v).expect("trie value overflow");
                assert!(v != u32::MAX, "trie value collides with sentinel");
                v
            }
            None => u32::MAX,
        };
        node_values.push(val);
        node_edge_lens.push(u32::try_from(node.next.len()).expect("edge count overflow"));
        for (&cp, child) in &node.next {
            edge_code_points.push(cp);
            queue.push_back(child);
        }
    }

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

    let mut w = Writer::new();

    // 1. available
    w.str_vec(&data.available);

    // 2. locales
    w.u32(u32::try_from(data.locales.len()).expect("locales overflow"));
    for (tag, meta) in &data.locales {
        w.str(tag);
        w.str_vec(&meta.co);
        w.str_vec(&meta.kn);
        w.str_vec(&meta.kf);
        w.str_vec(&meta.search_kf);
        match &meta.default_collation {
            Some(c) => {
                w.bool(true);
                w.str(c);
            }
            None => w.bool(false),
        }
        w.u8(sensitivity_tag(&meta.sensitivity));
        w.bool(meta.ignore_punctuation);
        w.bool(meta.search_ignore_punctuation);
    }

    // 3. flat elements (columnar)
    w.u32(u32::try_from(group_lens.len()).expect("element groups overflow"));
    w.buf.extend_from_slice(&group_lens);
    w.u32(u32::try_from(primaries.len()).expect("elements overflow"));
    for &p in &primaries {
        w.u32(p);
    }
    for &s in &secondaries {
        w.u16(s);
    }
    for &t in &tertiaries {
        w.u16(t);
    }
    w.buf.extend_from_slice(&flags);

    // 4. logical_resets
    w.u32(u32::try_from(data.logical_resets.len()).expect("logical_resets overflow"));
    for (k, &v) in &data.logical_resets {
        w.str(k);
        w.element(v);
    }

    // 5. prefixes
    w.u32(u32::try_from(data.prefixes.len()).expect("prefixes overflow"));
    for p in &data.prefixes {
        w.u32(u32::try_from(p.prefix.len()).expect("prefix len overflow"));
        for &cp in &p.prefix {
            w.u32(cp);
        }
        w.u32(u32::try_from(p.code_points.len()).expect("code_points len overflow"));
        for &cp in &p.code_points {
            w.u32(cp);
        }
        w.u32(u32::try_from(p.elements.len()).expect("prefix elements len overflow"));
        for &e in &p.elements {
            w.element(e);
        }
    }

    // 6. flat BFS trie
    w.u32(u32::try_from(node_values.len()).expect("trie nodes overflow"));
    for &v in &node_values {
        w.u32(v);
    }
    for &len in &node_edge_lens {
        w.u32(len);
    }
    w.u32(u32::try_from(edge_code_points.len()).expect("trie edges overflow"));
    // Delta-encode edge code points within each node for better zlib compression.
    let mut edge_pos = 0usize;
    for &len in &node_edge_lens {
        let len = len as usize;
        let mut prev = 0u32;
        for &cp in &edge_code_points[edge_pos..edge_pos + len] {
            w.u32(cp - prev);
            prev = cp;
        }
        edge_pos += len;
    }

    // 7. combining_classes
    w.u32(u32::try_from(data.combining_classes.len()).expect("combining_classes overflow"));
    for &[a, b, c] in &data.combining_classes {
        w.u32(a);
        w.u32(b);
        w.u32(c);
    }

    // 8. decimal_digit_zeros
    w.u32(u32::try_from(data.decimal_digit_zeros.len()).expect("decimal_digit_zeros overflow"));
    for &z in &data.decimal_digit_zeros {
        w.u32(z);
    }

    // 9. numeric_ordering_element
    w.element(data.numeric_ordering_element);

    // 10. han_ranges & han_ranks
    w.u32(u32::try_from(data.han_ranges.len()).expect("han_ranges overflow"));
    for &[a, b, c] in &data.han_ranges {
        w.u32(a);
        w.u32(b);
        w.u32(c);
    }
    w.u32(u32::try_from(data.han_ranks.len()).expect("han_ranks overflow"));
    for &r in &data.han_ranks {
        w.u32(r);
    }
    w.i64(data.han_implicit_start);
    w.i64(data.han_weight_step);

    // 11. primary_reordering
    w.u32(u32::try_from(data.primary_reordering.starts.len()).expect("starts overflow"));
    for &s in &data.primary_reordering.starts {
        w.i64(s);
    }
    w.u32(u32::try_from(data.primary_reordering.codes.len()).expect("codes overflow"));
    for (k, &v) in &data.primary_reordering.codes {
        w.str(k);
        w.u32(u32::try_from(v).expect("code index overflow"));
    }
    w.i64(data.primary_reordering.trailing);

    // 12. tailoring_index
    w.u32(u32::try_from(tailoring_index.len()).expect("tailoring locales overflow"));
    for (locale, collations) in &tailoring_index {
        w.str(locale);
        w.u32(u32::try_from(collations.len()).expect("tailoring collations overflow"));
        for (collation, &(offset, len)) in collations {
            w.str(collation);
            w.u32(offset);
            w.u32(len);
        }
    }

    let base_compressed = miniz_oxide::deflate::compress_to_vec_zlib(&w.buf, 9);
    let mut out = Vec::with_capacity(9 + base_compressed.len() + tailoring_blobs.len());
    out.extend_from_slice(b"FJCL");
    out.push(1);
    out.extend_from_slice(
        &u32::try_from(base_compressed.len())
            .expect("base section overflow")
            .to_le_bytes(),
    );
    out.extend_from_slice(&base_compressed);
    out.extend_from_slice(&tailoring_blobs);

    fs::write(&output, &out).expect("failed to write output collation_data.bin");
}
