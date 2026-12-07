//! Packs lunisolar calendar JSON (`chinese.json` / `dangi.json`) into a compact
//! zlib-compressed columnar binary (`FCL1`) for `.rodata` embedding.
use serde::Deserialize;
use std::env;
use std::fs;
use std::process;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Wrapper {
    data: LunisolarRaw,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LunisolarRaw {
    first_year: i32,
    end_day: i64,
    checkpoints: Vec<i64>,
    dictionary: Vec<u32>,
    years: String,
}

fn digit(byte: u8) -> u16 {
    match byte {
        b'A'..=b'Z' => u16::from(byte - b'A'),
        b'a'..=b'z' => u16::from(byte - b'a') + 26,
        b'0'..=b'9' => u16::from(byte - b'0') + 52,
        b'-' => 62,
        b'_' => 63,
        _ => panic!("invalid base64url digit: {byte}"),
    }
}

fn main() {
    let mut args = env::args().skip(1);
    let (Some(input_path), Some(output_path), None) = (args.next(), args.next(), args.next())
    else {
        eprintln!("usage: pack_calendar <input.json> <output.zlib>");
        process::exit(1);
    };
    let input = fs::read(&input_path).unwrap_or_else(|e| {
        eprintln!("failed to read {input_path}: {e}");
        process::exit(1);
    });
    let wrapper: Wrapper = serde_json::from_slice(&input).unwrap_or_else(|e| {
        eprintln!("failed to parse {input_path}: {e}");
        process::exit(1);
    });
    let raw = wrapper.data;
    assert!(
        !raw.years.is_empty() && raw.years.len() % 2 == 0,
        "invalid years string length"
    );
    let year_count = raw.years.len() / 2;
    let dict_len = u16::try_from(raw.dictionary.len()).expect("dictionary too large");
    let start_day = *raw.checkpoints.first().expect("missing start checkpoint");

    let mut lo = Vec::with_capacity(year_count);
    let mut hi = Vec::with_capacity(year_count);
    for pair in raw.years.as_bytes().chunks_exact(2) {
        let idx = digit(pair[0]) * 64 + digit(pair[1]);
        assert!(
            usize::from(idx) < raw.dictionary.len(),
            "index out of bounds"
        );
        lo.push((idx & 0xff) as u8);
        hi.push((idx >> 8) as u8);
    }

    let mut buf = Vec::with_capacity(30 + raw.dictionary.len() * 4 + year_count * 2);
    buf.extend_from_slice(b"FCL1");
    buf.extend_from_slice(&raw.first_year.to_le_bytes());
    buf.extend_from_slice(&start_day.to_le_bytes());
    buf.extend_from_slice(&raw.end_day.to_le_bytes());
    buf.extend_from_slice(&dict_len.to_le_bytes());
    buf.extend_from_slice(
        &u32::try_from(year_count)
            .expect("too many years")
            .to_le_bytes(),
    );
    for &entry in &raw.dictionary {
        buf.extend_from_slice(&entry.to_le_bytes());
    }
    buf.extend_from_slice(&lo);
    buf.extend_from_slice(&hi);

    let compressed = miniz_oxide::deflate::compress_to_vec_zlib(&buf, 10);
    if let Err(e) = fs::write(&output_path, compressed) {
        eprintln!("failed to write {output_path}: {e}");
        process::exit(1);
    }
}
