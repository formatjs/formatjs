use crate::extractor::{
    MessageDescriptor, MessageExtraction, extract_messages_from_embedded_script,
    flatten_message_descriptors,
};
use crate::hbs_extractor::extract_messages_from_hbs_snippet;
use anyhow::Result;
use oxc_span::SourceType;
use std::collections::HashMap;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub fn extract_messages_from_gts_source(
    source_text: &str,
    file_path: &Path,
    is_typescript: bool,
    extract_source_location: bool,
    component_names: &[String],
    function_names: &[String],
    pragma_meta: HashMap<String, String>,
    preserve_whitespace: bool,
    flatten: bool,
    throws: bool,
) -> Result<Vec<MessageDescriptor>> {
    let extraction = extract_messages_from_gts_source_with_diagnostics(
        source_text,
        file_path,
        is_typescript,
        extract_source_location,
        component_names,
        function_names,
        pragma_meta,
        preserve_whitespace,
        flatten,
        throws,
    )?;
    for error in extraction.errors {
        eprintln!("{error}");
    }
    Ok(extraction.messages)
}

#[allow(clippy::too_many_arguments)]
pub fn extract_messages_from_gts_source_with_diagnostics(
    source_text: &str,
    file_path: &Path,
    is_typescript: bool,
    extract_source_location: bool,
    component_names: &[String],
    function_names: &[String],
    pragma_meta: HashMap<String, String>,
    preserve_whitespace: bool,
    flatten: bool,
    throws: bool,
) -> Result<MessageExtraction> {
    let (transformed_script, templates) = split_gts_templates(source_text);

    let source_type = if is_typescript {
        SourceType::default().with_typescript(true)
    } else {
        SourceType::default()
    };

    let script_extraction = extract_messages_from_embedded_script(
        &transformed_script,
        0,
        0,
        file_path,
        source_type,
        extract_source_location,
        component_names,
        function_names,
        pragma_meta,
        preserve_whitespace,
        throws,
        false,
    )?
    .expect("gts script extraction without ignore_parse_errors always returns Some");

    let mut messages = script_extraction.messages;
    let errors = script_extraction.errors;

    for template in templates {
        let hbs_messages = extract_messages_from_hbs_snippet(
            &source_text[template.content_start..template.content_end],
            template.content_start,
            file_path,
            extract_source_location,
            preserve_whitespace,
        );
        messages.extend(hbs_messages);
    }

    flatten_message_descriptors(
        MessageExtraction { messages, errors },
        source_text,
        file_path,
        flatten,
        throws,
    )
}

struct TemplateSpan {
    tag_start: usize,
    content_start: usize,
    content_end: usize,
    tag_end: usize,
    is_expression: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PrevToken {
    None,
    ExprPrefix,
    Other,
}

/// Split `<template>...</template>` tags from `.gts`/`.gjs` source, replacing each tag with an
/// equal-byte-length, same-line-count JS/TS placeholder (`null` in expression position, `;` in
/// class-body or statement position) so OXC parses the surrounding code with exact offsets.
fn split_gts_templates(source: &str) -> (String, Vec<TemplateSpan>) {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut pos = 0usize;
    let mut prev_token = PrevToken::None;
    let mut templates = Vec::new();
    let mut template_expr_brace_depths: Vec<usize> = Vec::new();

    while pos < len {
        let b = bytes[pos];

        // Whitespace
        if b.is_ascii_whitespace() {
            pos += 1;
            continue;
        }

        // Single-line comment
        if b == b'/' && pos + 1 < len && bytes[pos + 1] == b'/' {
            pos += 2;
            while pos < len && bytes[pos] != b'\n' {
                pos += 1;
            }
            continue;
        }

        // Block comment
        if b == b'/' && pos + 1 < len && bytes[pos + 1] == b'*' {
            pos += 2;
            if let Some(rel) = source[pos..].find("*/") {
                pos += rel + 2;
            } else {
                pos = len;
            }
            continue;
        }

        // String literals
        if b == b'\'' || b == b'"' {
            pos = skip_js_string(bytes, pos);
            prev_token = PrevToken::Other;
            continue;
        }

        // Template literal
        if b == b'`' {
            pos = scan_template_literal_chunk(bytes, pos + 1, &mut template_expr_brace_depths);
            prev_token = PrevToken::Other;
            continue;
        }

        // Track closing `}` of `${ ... }` inside template literals
        if b == b'{' {
            if let Some(depth) = template_expr_brace_depths.last_mut() {
                *depth += 1;
            }
            pos += 1;
            prev_token = PrevToken::Other;
            continue;
        }
        if b == b'}' {
            if let Some(depth) = template_expr_brace_depths.last_mut() {
                if *depth == 0 {
                    template_expr_brace_depths.pop();
                    pos = scan_template_literal_chunk(
                        bytes,
                        pos + 1,
                        &mut template_expr_brace_depths,
                    );
                    prev_token = PrevToken::Other;
                    continue;
                } else {
                    *depth -= 1;
                }
            }
            pos += 1;
            prev_token = PrevToken::Other;
            continue;
        }

        // Regex literal heuristic
        if b == b'/' && prev_token == PrevToken::ExprPrefix {
            if let Some(end) = try_skip_regex_literal(bytes, pos) {
                pos = end;
                prev_token = PrevToken::Other;
                continue;
            }
        }

        // Check for `<template>` tag
        if b == b'<'
            && bytes[pos..].starts_with(b"<template>")
            && let Some((content_end, tag_end)) = find_closing_template_tag(source, pos + 10)
        {
            let is_expression = prev_token == PrevToken::ExprPrefix;
            templates.push(TemplateSpan {
                tag_start: pos,
                content_start: pos + 10,
                content_end,
                tag_end,
                is_expression,
            });
            pos = tag_end;
            prev_token = PrevToken::Other;
            continue;
        }

        // Identifiers / keywords
        if b.is_ascii_alphabetic() || b == b'_' || b == b'$' {
            let start = pos;
            pos += 1;
            while pos < len
                && (bytes[pos].is_ascii_alphanumeric() || bytes[pos] == b'_' || bytes[pos] == b'$')
            {
                pos += 1;
            }
            let word = &source[start..pos];
            prev_token = if matches!(
                word,
                "return" | "default" | "yield" | "await" | "throw" | "case" | "export"
            ) {
                PrevToken::ExprPrefix
            } else {
                PrevToken::Other
            };
            continue;
        }

        // Multi-char operators that precede an expression
        if bytes[pos..].starts_with(b"=>")
            || bytes[pos..].starts_with(b"&&")
            || bytes[pos..].starts_with(b"||")
            || bytes[pos..].starts_with(b"??")
        {
            pos += 2;
            prev_token = PrevToken::ExprPrefix;
            continue;
        }

        // Single-char punctuation
        prev_token = if matches!(b, b'=' | b'(' | b'[' | b',' | b':' | b'?' | b'!') {
            PrevToken::ExprPrefix
        } else {
            PrevToken::Other
        };
        pos += 1;
    }

    if templates.is_empty() {
        return (source.to_string(), templates);
    }

    // Build transformed script with exact same byte length and newline positions
    let mut out = bytes.to_vec();
    for t in &templates {
        let placeholder: &[u8] = if t.is_expression { b"null" } else { b";" };
        for (i, byte) in out[t.tag_start..t.tag_end].iter_mut().enumerate() {
            if i < placeholder.len() {
                *byte = placeholder[i];
            } else if *byte != b'\n' && *byte != b'\r' {
                *byte = b' ';
            }
        }
    }

    let transformed = String::from_utf8(out).expect("replacing ASCII bytes preserves valid UTF-8");
    (transformed, templates)
}

fn find_closing_template_tag(source: &str, start: usize) -> Option<(usize, usize)> {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut pos = start;

    while pos < len {
        if bytes[pos..].starts_with(b"<!--") {
            pos += 4;
            if let Some(rel) = source[pos..].find("-->") {
                pos += rel + 3;
            } else {
                return None;
            }
            continue;
        }

        if bytes[pos..].starts_with(b"{{!--") {
            pos += 5;
            if let Some(rel) = source[pos..].find("--}}") {
                pos += rel + 4;
            } else {
                return None;
            }
            continue;
        }

        if bytes[pos..].starts_with(b"{{") {
            pos += 2;
            while pos < len && !bytes[pos..].starts_with(b"}}") {
                if bytes[pos] == b'\'' || bytes[pos] == b'"' {
                    pos = skip_js_string(bytes, pos);
                } else {
                    pos += 1;
                }
            }
            if pos + 2 <= len {
                pos += 2;
            }
            continue;
        }

        if bytes[pos..].starts_with(b"</template>") {
            return Some((pos, pos + 11));
        }

        pos += 1;
    }

    None
}

fn skip_js_string(bytes: &[u8], start: usize) -> usize {
    let quote = bytes[start];
    let mut pos = start + 1;
    while pos < bytes.len() {
        let b = bytes[pos];
        if b == b'\\' {
            pos += 2;
            continue;
        }
        if b == quote {
            return pos + 1;
        }
        pos += 1;
    }
    bytes.len()
}

fn scan_template_literal_chunk(
    bytes: &[u8],
    mut pos: usize,
    brace_depths: &mut Vec<usize>,
) -> usize {
    while pos < bytes.len() {
        let b = bytes[pos];
        if b == b'\\' {
            pos += 2;
            continue;
        }
        if b == b'`' {
            return pos + 1;
        }
        if b == b'$' && pos + 1 < bytes.len() && bytes[pos + 1] == b'{' {
            brace_depths.push(0);
            return pos + 2;
        }
        pos += 1;
    }
    bytes.len()
}

fn try_skip_regex_literal(bytes: &[u8], start: usize) -> Option<usize> {
    let mut pos = start + 1;
    let mut in_class = false;
    while pos < bytes.len() {
        let b = bytes[pos];
        if b == b'\n' || b == b'\r' {
            return None;
        }
        if b == b'\\' {
            pos += 2;
            continue;
        }
        if b == b'[' {
            in_class = true;
            pos += 1;
            continue;
        }
        if b == b']' {
            in_class = false;
            pos += 1;
            continue;
        }
        if b == b'/' && !in_class {
            pos += 1;
            while pos < bytes.len() && bytes[pos].is_ascii_alphabetic() {
                pos += 1;
            }
            return Some(pos);
        }
        pos += 1;
    }
    None
}
