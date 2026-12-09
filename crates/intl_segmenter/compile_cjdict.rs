use icu_provider::prelude::*;
use icu_segmenter::provider::{Baked, SegmenterDictionaryAutoV1};
use std::fs;

fn main() {
    let out_path = std::env::args()
        .nth(1)
        .expect("usage: compile_cjdict <output_path>");
    let req = DataRequest {
        id: DataIdentifierBorrowed::for_marker_attributes(DataMarkerAttributes::from_str_or_panic(
            "cjdict",
        )),
        ..Default::default()
    };
    let response: DataResponse<SegmenterDictionaryAutoV1> = Baked
        .load(req)
        .expect("failed to load Baked SegmenterDictionaryAutoV1 cjdict");
    let raw_bytes = response.payload.get().trie_data.as_bytes();
    let compressed = formatjs_intl_data_build::compress_lzma1(raw_bytes);
    fs::write(&out_path, &compressed).expect("failed to write compressed cjdict");
}
