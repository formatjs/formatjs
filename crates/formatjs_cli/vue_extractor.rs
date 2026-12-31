use crate::extractor::{
    MessageDescriptor, MessageExtraction, extract_messages_from_embedded_script,
    flatten_message_descriptors,
};
use anyhow::Result;
use oxc_span::SourceType;
use std::collections::HashMap;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub fn extract_messages_from_vue_source(
    source_text: &str,
    file_path: &Path,
    extract_source_location: bool,
    component_names: &[String],
    function_names: &[String],
    pragma_meta: HashMap<String, String>,
    preserve_whitespace: bool,
    flatten: bool,
    throws: bool,
) -> Result<Vec<MessageDescriptor>> {
    let extraction = extract_messages_from_vue_source_with_diagnostics(
        source_text,
        file_path,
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
pub fn extract_messages_from_vue_source_with_diagnostics(
    source_text: &str,
    file_path: &Path,
    extract_source_location: bool,
    component_names: &[String],
    function_names: &[String],
    pragma_meta: HashMap<String, String>,
    preserve_whitespace: bool,
    flatten: bool,
    throws: bool,
) -> Result<MessageExtraction> {
    let sfc = parse_vue_sfc(source_text);
    let mut messages = Vec::new();
    let mut errors = Vec::new();

    if let Some(template) = sfc.template {
        let mut exprs = Vec::new();
        collect_vue_template_expressions(
            &source_text[template.content_start..template.content_end],
            template.content_start,
            &mut exprs,
        );
        let template_source_type = SourceType::default().with_typescript(true);
        for expr in exprs {
            if expr.content.trim().is_empty() {
                continue;
            }
            let wrapped = format!("({})", expr.content);
            let extracted = extract_messages_from_embedded_script(
                &wrapped,
                expr.offset,
                1,
                file_path,
                template_source_type,
                extract_source_location,
                component_names,
                function_names,
                pragma_meta.clone(),
                preserve_whitespace,
                throws,
                true,
            )?;
            if let Some(ext) = extracted {
                messages.extend(ext.messages);
                errors.extend(ext.errors);
            } else if expr.is_v_for
                && let Some((rhs, rhs_rel_offset)) = split_v_for_rhs(expr.content)
            {
                let rhs_wrapped = format!("({rhs})");
                if let Some(ext) = extract_messages_from_embedded_script(
                    &rhs_wrapped,
                    expr.offset + rhs_rel_offset,
                    1,
                    file_path,
                    template_source_type,
                    extract_source_location,
                    component_names,
                    function_names,
                    pragma_meta.clone(),
                    preserve_whitespace,
                    throws,
                    true,
                )? {
                    messages.extend(ext.messages);
                    errors.extend(ext.errors);
                }
            }
        }
    }

    for script in [sfc.script, sfc.script_setup].into_iter().flatten() {
        let content = &source_text[script.content_start..script.content_end];
        let ext = extract_messages_from_embedded_script(
            content,
            script.content_start,
            0,
            file_path,
            script.source_type,
            extract_source_location,
            component_names,
            function_names,
            pragma_meta.clone(),
            preserve_whitespace,
            throws,
            false,
        )?
        .expect("vue script extraction without ignore_parse_errors always returns Some");
        messages.extend(ext.messages);
        errors.extend(ext.errors);
    }

    flatten_message_descriptors(
        MessageExtraction { messages, errors },
        source_text,
        file_path,
        flatten,
        throws,
    )
}

struct SfcBlock {
    content_start: usize,
    content_end: usize,
    source_type: SourceType,
}

struct VueSfc {
    template: Option<SfcBlock>,
    script: Option<SfcBlock>,
    script_setup: Option<SfcBlock>,
}

struct VueExpr<'a> {
    content: &'a str,
    offset: usize,
    is_v_for: bool,
}

fn source_type_from_lang(lang: Option<&str>) -> SourceType {
    match lang.map(|l| l.trim().to_ascii_lowercase()).as_deref() {
        Some("ts") => SourceType::default().with_typescript(true),
        Some("tsx") => SourceType::default().with_typescript(true).with_jsx(true),
        Some("jsx") => SourceType::default().with_jsx(true),
        _ => SourceType::default().with_jsx(true),
    }
}

fn parse_vue_sfc(source: &str) -> VueSfc {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut pos = 0usize;
    let mut sfc = VueSfc {
        template: None,
        script: None,
        script_setup: None,
    };

    while pos < len {
        if bytes[pos..].starts_with(b"<!--") {
            pos += 4;
            if let Some(rel) = source[pos..].find("-->") {
                pos += rel + 3;
            } else {
                break;
            }
            continue;
        }

        if bytes[pos] == b'<'
            && pos + 1 < len
            && bytes[pos + 1].is_ascii_alphabetic()
            && let Some(tag) = parse_open_tag(source, pos)
        {
            let tag_lower = tag.name.to_ascii_lowercase();
            let content_start = tag.end;

            if tag.self_closing {
                pos = tag.end;
                continue;
            }

            if tag_lower == "template" {
                let (content_end, close_end) =
                    find_matching_nested_close(source, content_start, "template");
                let lang = tag.get_attr("lang");
                if sfc.template.is_none()
                    && (lang.is_none() || lang.is_some_and(|l| l.eq_ignore_ascii_case("html")))
                {
                    sfc.template = Some(SfcBlock {
                        content_start,
                        content_end,
                        source_type: SourceType::default(),
                    });
                }
                pos = close_end;
                continue;
            }

            if tag_lower == "script" {
                let (content_end, close_end) = find_script_close(source, content_start);
                let is_setup = tag.has_attr("setup");
                let block = SfcBlock {
                    content_start,
                    content_end,
                    source_type: source_type_from_lang(tag.get_attr("lang")),
                };
                if is_setup {
                    sfc.script_setup = Some(block);
                } else {
                    sfc.script = Some(block);
                }
                pos = close_end;
                continue;
            }

            // Skip <style> and any other top-level custom blocks
            let (_, close_end) = find_simple_close(source, content_start, &tag_lower);
            pos = close_end;
            continue;
        }

        pos += 1;
    }

    sfc
}

struct OpenTag<'a> {
    name: &'a str,
    attrs: Vec<TagAttr<'a>>,
    end: usize,
    self_closing: bool,
}

struct TagAttr<'a> {
    name: &'a str,
    value: Option<(&'a str, usize)>,
}

impl<'a> OpenTag<'a> {
    fn get_attr(&self, key: &str) -> Option<&'a str> {
        self.attrs
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(key))
            .and_then(|a| a.value.map(|(v, _)| v))
    }

    fn has_attr(&self, key: &str) -> bool {
        self.attrs.iter().any(|a| a.name.eq_ignore_ascii_case(key))
    }
}

fn parse_open_tag(source: &str, start: usize) -> Option<OpenTag<'_>> {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut pos = start + 1;
    let name_start = pos;
    while pos < len
        && (bytes[pos].is_ascii_alphanumeric() || matches!(bytes[pos], b'-' | b'_' | b':' | b'.'))
    {
        pos += 1;
    }
    if pos == name_start {
        return None;
    }
    let name = &source[name_start..pos];
    let mut attrs = Vec::new();

    while pos < len {
        while pos < len && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= len {
            return None;
        }
        if bytes[pos] == b'>' {
            return Some(OpenTag {
                name,
                attrs,
                end: pos + 1,
                self_closing: false,
            });
        }
        if bytes[pos..].starts_with(b"/>") {
            return Some(OpenTag {
                name,
                attrs,
                end: pos + 2,
                self_closing: true,
            });
        }

        let attr_start = pos;
        while pos < len
            && !bytes[pos].is_ascii_whitespace()
            && !matches!(bytes[pos], b'=' | b'>' | b'/')
        {
            pos += 1;
        }
        if pos == attr_start {
            pos += 1;
            continue;
        }
        let attr_name = &source[attr_start..pos];

        while pos < len && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }

        let mut value = None;
        if pos < len && bytes[pos] == b'=' {
            pos += 1;
            while pos < len && bytes[pos].is_ascii_whitespace() {
                pos += 1;
            }
            if pos < len && (bytes[pos] == b'"' || bytes[pos] == b'\'') {
                let quote = bytes[pos];
                pos += 1;
                let val_start = pos;
                while pos < len && bytes[pos] != quote {
                    pos += 1;
                }
                value = Some((&source[val_start..pos], val_start));
                if pos < len {
                    pos += 1;
                }
            } else {
                let val_start = pos;
                while pos < len
                    && !bytes[pos].is_ascii_whitespace()
                    && bytes[pos] != b'>'
                    && !(bytes[pos] == b'/' && pos + 1 < len && bytes[pos + 1] == b'>')
                {
                    pos += 1;
                }
                value = Some((&source[val_start..pos], val_start));
            }
        }

        attrs.push(TagAttr {
            name: attr_name,
            value,
        });
    }

    None
}

fn find_matching_nested_close(source: &str, start: usize, tag_name: &str) -> (usize, usize) {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut pos = start;
    let mut depth = 1usize;

    while pos < len {
        if bytes[pos..].starts_with(b"<!--") {
            pos += 4;
            if let Some(rel) = source[pos..].find("-->") {
                pos += rel + 3;
            } else {
                return (len, len);
            }
            continue;
        }

        if bytes[pos] == b'<' {
            if pos + 1 < len && bytes[pos + 1] == b'/' {
                let close_start = pos;
                let name_start = pos + 2;
                let mut p = name_start;
                while p < len && (bytes[p].is_ascii_alphanumeric() || bytes[p] == b'-') {
                    p += 1;
                }
                if source[name_start..p].eq_ignore_ascii_case(tag_name) {
                    while p < len && bytes[p] != b'>' {
                        p += 1;
                    }
                    let close_end = if p < len { p + 1 } else { len };
                    depth -= 1;
                    if depth == 0 {
                        return (close_start, close_end);
                    }
                    pos = close_end;
                    continue;
                }
            } else if pos + 1 < len
                && bytes[pos + 1].is_ascii_alphabetic()
                && let Some(open) = parse_open_tag(source, pos)
            {
                if open.name.eq_ignore_ascii_case(tag_name) && !open.self_closing {
                    depth += 1;
                }
                pos = open.end;
                continue;
            }
        }

        pos += 1;
    }

    (len, len)
}

fn find_simple_close(source: &str, start: usize, tag_name: &str) -> (usize, usize) {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut pos = start;

    while pos < len {
        if bytes[pos] == b'<' && pos + 1 < len && bytes[pos + 1] == b'/' {
            let close_start = pos;
            let name_start = pos + 2;
            let mut p = name_start;
            while p < len && (bytes[p].is_ascii_alphanumeric() || bytes[p] == b'-') {
                p += 1;
            }
            if source[name_start..p].eq_ignore_ascii_case(tag_name) {
                while p < len && bytes[p] != b'>' {
                    p += 1;
                }
                return (close_start, if p < len { p + 1 } else { len });
            }
        }
        pos += 1;
    }

    (len, len)
}

fn find_script_close(source: &str, start: usize) -> (usize, usize) {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut pos = start;

    while pos < len {
        let b = bytes[pos];
        if b == b'\'' || b == b'"' {
            let quote = b;
            pos += 1;
            while pos < len {
                if bytes[pos] == b'\\' {
                    pos += 2;
                    continue;
                }
                if bytes[pos] == quote {
                    pos += 1;
                    break;
                }
                pos += 1;
            }
            continue;
        }
        if b == b'`' {
            pos += 1;
            while pos < len {
                if bytes[pos] == b'\\' {
                    pos += 2;
                    continue;
                }
                if bytes[pos] == b'`' {
                    pos += 1;
                    break;
                }
                pos += 1;
            }
            continue;
        }
        if b == b'/' && pos + 1 < len && bytes[pos + 1] == b'/' {
            pos += 2;
            while pos < len && bytes[pos] != b'\n' {
                pos += 1;
            }
            continue;
        }
        if b == b'/' && pos + 1 < len && bytes[pos + 1] == b'*' {
            pos += 2;
            if let Some(rel) = source[pos..].find("*/") {
                pos += rel + 2;
            } else {
                return (len, len);
            }
            continue;
        }
        if b == b'<' && pos + 1 < len && bytes[pos + 1] == b'/' {
            let close_start = pos;
            let name_start = pos + 2;
            let mut p = name_start;
            while p < len && bytes[p].is_ascii_alphabetic() {
                p += 1;
            }
            if source[name_start..p].eq_ignore_ascii_case("script") {
                while p < len && bytes[p] != b'>' {
                    p += 1;
                }
                return (close_start, if p < len { p + 1 } else { len });
            }
        }
        pos += 1;
    }

    (len, len)
}

fn is_void_html_element(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn is_vue_directive_attr(name: &str) -> bool {
    name.starts_with("v-") || name.starts_with(':') || name.starts_with('@')
}

fn collect_vue_template_expressions<'a>(
    template: &'a str,
    base_offset: usize,
    out: &mut Vec<VueExpr<'a>>,
) {
    let mut pos = 0usize;
    walk_vue_children(template, &mut pos, base_offset, None, out);
}

/// Recursively walk Vue template children, visiting child nodes before element directive props
/// to match `vue_extractor.ts` traversal order.
fn walk_vue_children<'a>(
    template: &'a str,
    pos: &mut usize,
    base_offset: usize,
    parent_tag: Option<&str>,
    out: &mut Vec<VueExpr<'a>>,
) {
    let bytes = template.as_bytes();
    let len = bytes.len();

    while *pos < len {
        if bytes[*pos..].starts_with(b"<!--") {
            *pos += 4;
            if let Some(rel) = template[*pos..].find("-->") {
                *pos += rel + 3;
            } else {
                *pos = len;
            }
            continue;
        }

        // Interpolation {{ ... }}
        if bytes[*pos..].starts_with(b"{{") {
            let expr_start = *pos + 2;
            if let Some((expr_end, after_close)) = find_vue_interpolation_end(template, expr_start)
            {
                out.push(VueExpr {
                    content: &template[expr_start..expr_end],
                    offset: base_offset + expr_start,
                    is_v_for: false,
                });
                *pos = after_close;
            } else {
                *pos += 2;
            }
            continue;
        }

        // Closing tag </...>
        if bytes[*pos] == b'<' && *pos + 1 < len && bytes[*pos + 1] == b'/' {
            let name_start = *pos + 2;
            let mut p = name_start;
            while p < len
                && (bytes[p].is_ascii_alphanumeric()
                    || matches!(bytes[p], b'-' | b'_' | b':' | b'.'))
            {
                p += 1;
            }
            let close_name = &template[name_start..p];
            while p < len && bytes[p] != b'>' {
                p += 1;
            }
            let close_end = if p < len { p + 1 } else { len };

            if let Some(expected) = parent_tag {
                if close_name.eq_ignore_ascii_case(expected) {
                    *pos = close_end;
                    return;
                }
            }
            *pos = close_end;
            continue;
        }

        // Opening tag <...>
        if bytes[*pos] == b'<'
            && *pos + 1 < len
            && bytes[*pos + 1].is_ascii_alphabetic()
            && let Some(tag) = parse_open_tag(template, *pos)
        {
            *pos = tag.end;
            let directive_exprs: Vec<VueExpr<'a>> = tag
                .attrs
                .iter()
                .filter(|attr| is_vue_directive_attr(attr.name))
                .filter_map(|attr| {
                    let (val, val_start) = attr.value?;
                    Some(VueExpr {
                        content: val,
                        offset: base_offset + val_start,
                        is_v_for: attr.name == "v-for",
                    })
                })
                .collect();

            if !tag.self_closing && !is_void_html_element(tag.name) {
                walk_vue_children(template, pos, base_offset, Some(tag.name), out);
            }

            out.extend(directive_exprs);
            continue;
        }

        *pos += 1;
    }
}

fn find_vue_interpolation_end(template: &str, start: usize) -> Option<(usize, usize)> {
    let bytes = template.as_bytes();
    let len = bytes.len();
    let mut pos = start;
    let mut brace_depth = 0usize;

    while pos < len {
        let b = bytes[pos];
        if b == b'\'' || b == b'"' {
            let quote = b;
            pos += 1;
            while pos < len {
                if bytes[pos] == b'\\' {
                    pos += 2;
                    continue;
                }
                if bytes[pos] == quote {
                    pos += 1;
                    break;
                }
                pos += 1;
            }
            continue;
        }
        if b == b'`' {
            pos += 1;
            while pos < len {
                if bytes[pos] == b'\\' {
                    pos += 2;
                    continue;
                }
                if bytes[pos] == b'`' {
                    pos += 1;
                    break;
                }
                pos += 1;
            }
            continue;
        }
        if b == b'/' && pos + 1 < len && bytes[pos + 1] == b'/' {
            pos += 2;
            while pos < len && bytes[pos] != b'\n' {
                pos += 1;
            }
            continue;
        }
        if b == b'/' && pos + 1 < len && bytes[pos + 1] == b'*' {
            pos += 2;
            if let Some(rel) = template[pos..].find("*/") {
                pos += rel + 2;
            } else {
                return None;
            }
            continue;
        }
        if b == b'{' {
            brace_depth += 1;
            pos += 1;
            continue;
        }
        if b == b'}' {
            if brace_depth > 0 {
                brace_depth -= 1;
                pos += 1;
                continue;
            }
            if pos + 1 < len && bytes[pos + 1] == b'}' {
                return Some((pos, pos + 2));
            }
        }
        pos += 1;
    }

    None
}

/// Extract the right-hand side expression of a `v-for` directive like `(item, i) of items` or
/// `item in getItems(...)`.
fn split_v_for_rhs(expr: &str) -> Option<(&str, usize)> {
    let bytes = expr.as_bytes();
    let len = bytes.len();
    let mut pos = 0usize;
    let mut paren = 0usize;
    let mut brace = 0usize;
    let mut bracket = 0usize;

    while pos < len {
        match bytes[pos] {
            b'(' => paren += 1,
            b')' => paren = paren.saturating_sub(1),
            b'{' => brace += 1,
            b'}' => brace = brace.saturating_sub(1),
            b'[' => bracket += 1,
            b']' => bracket = bracket.saturating_sub(1),
            b if b.is_ascii_whitespace() && paren == 0 && brace == 0 && bracket == 0 => {
                let mut kw_start = pos;
                while kw_start < len && bytes[kw_start].is_ascii_whitespace() {
                    kw_start += 1;
                }
                for kw in ["in", "of"] {
                    let kw_end = kw_start + kw.len();
                    if expr[kw_start..].starts_with(kw)
                        && kw_end < len
                        && bytes[kw_end].is_ascii_whitespace()
                    {
                        let mut rhs_start = kw_end;
                        while rhs_start < len && bytes[rhs_start].is_ascii_whitespace() {
                            rhs_start += 1;
                        }
                        if rhs_start < len {
                            return Some((&expr[rhs_start..], rhs_start));
                        }
                    }
                }
            }
            _ => {}
        }
        pos += 1;
    }

    None
}
