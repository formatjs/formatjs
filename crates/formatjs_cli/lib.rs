pub mod android_resources;
mod apple_printf;
pub mod apple_resources;
pub mod compile;
pub mod compile_folder;
pub mod extract;
pub mod extractor;
pub mod formatters;
pub mod gts_extractor;
pub mod hbs_extractor;
pub mod id_generator;
pub mod java_printf;
pub mod lint;
pub mod plural_categories;
mod plural_categories_data;
mod printf_validation;
pub mod python_extractor;
pub mod rust_extractor;
pub mod static_evaluation;
pub mod svelte_extractor;
pub mod transform;
pub mod verify;
pub mod vue_extractor;
pub mod xcstrings;

/// Build a `WalkDir` traversal, disabling `follow_links` on WASI.
///
/// `walkdir` v3 unconditionally requests `same-file` handles for loop detection
/// whenever `follow_links(true)` is enabled, which always errors on WASI
/// because `same-file` does not support WASI.
pub(crate) fn walk_dir(path: impl AsRef<std::path::Path>, follow_links: bool) -> walkdir::WalkDir {
    walkdir::WalkDir::new(path).follow_links(follow_links && !cfg!(target_os = "wasi"))
}
