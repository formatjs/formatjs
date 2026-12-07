//! Compresses a single file with zlib (level 10) for embedding in `.rodata`.
use std::env;
use std::fs;
use std::process;

fn main() {
    let mut args = env::args().skip(1);
    let (Some(input_path), Some(output_path), None) = (args.next(), args.next(), args.next())
    else {
        eprintln!("usage: zlib <input> <output>");
        process::exit(1);
    };
    let input = fs::read(&input_path).unwrap_or_else(|error| {
        eprintln!("failed to read {input_path}: {error}");
        process::exit(1);
    });
    let compressed = miniz_oxide::deflate::compress_to_vec_zlib(&input, 10);
    if let Err(error) = fs::write(&output_path, compressed) {
        eprintln!("failed to write {output_path}: {error}");
        process::exit(1);
    }
}
