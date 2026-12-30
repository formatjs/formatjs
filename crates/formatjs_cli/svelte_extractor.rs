use crate::extractor::{
    MessageDescriptor, MessageExtraction, extract_messages_from_embedded_script,
    flatten_message_descriptors,
};
use anyhow::Result;
use oxc_span::SourceType;
use std::collections::HashMap;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub fn extract_messages_from_svelte_source(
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
    let extraction = extract_messages_from_svelte_source_with_diagnostics(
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
pub fn extract_messages_from_svelte_source_with_diagnostics(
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
    let parsed = parse_svelte_file(source_text);
    let mut messages = Vec::new();
    let mut errors = Vec::new();

    let expr_source_type = SourceType::default().with_typescript(true);
    let jsx_source_type = SourceType::default().with_typescript(true).with_jsx(true);

    for item in parsed.template_items {
        match item {
            SvelteTemplateItem::Expression { content, offset } => {
                if content.trim().is_empty() {
                    continue;
                }
                let wrapped = format!("({content})");
                if let Some(ext) = extract_messages_from_embedded_script(
                    &wrapped,
                    offset,
                    1,
                    file_path,
                    expr_source_type,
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
            SvelteTemplateItem::ConstDeclaration { content, offset } => {
                if let Some(ext) = extract_messages_from_embedded_script(
                    content,
                    offset,
                    0,
                    file_path,
                    expr_source_type,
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
            SvelteTemplateItem::MessageComponent {
                synthetic_jsx,
                tag_start,
                tag_end,
            } => {
                if let Some(mut ext) = extract_messages_from_embedded_script(
                    &synthetic_jsx,
                    0,
                    0,
                    file_path,
                    jsx_source_type,
                    extract_source_location,
                    component_names,
                    function_names,
                    pragma_meta.clone(),
                    preserve_whitespace,
                    throws,
                    true,
                )? {
                    if extract_source_location {
                        for msg in &mut ext.messages {
                            msg.start = Some(tag_start as u32);
                            msg.end = Some(tag_end as u32);
                        }
                    }
                    messages.extend(ext.messages);
                    errors.extend(ext.errors);
                }
            }
        }
    }

    for script in [parsed.instance_script, parsed.module_script]
        .into_iter()
        .flatten()
    {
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
        .expect("svelte script extraction without ignore_parse_errors always returns Some");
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

struct ScriptBlock {
    content_start: usize,
    content_end: usize,
    source_type: SourceType,
}

enum SvelteTemplateItem<'a> {
    Expression {
        content: &'a str,
        offset: usize,
    },
    ConstDeclaration {
        content: &'a str,
        offset: usize,
    },
    MessageComponent {
        synthetic_jsx: String,
        tag_start: usize,
        tag_end: usize,
    },
}

struct ParsedSvelte<'a> {
    template_items: Vec<SvelteTemplateItem<'a>>,
    instance_script: Option<ScriptBlock>,
    module_script: Option<ScriptBlock>,
}

enum SvelteAttrValue<'a> {
    Boolean,
    Static(&'a str),
    Expression { content: &'a str, offset: usize },
    Interpolated(Vec<(&'a str, usize)>),
}

struct SvelteAttr<'a> {
    name: Option<&'a str>,
    value: SvelteAttrValue<'a>,
}

struct SvelteOpenTag<'a> {
    name: &'a str,
    attrs: Vec<SvelteAttr<'a>>,
    start: usize,
    end: usize,
    self_closing: bool,
}

impl<'a> SvelteOpenTag<'a> {
    fn get_static_attr(&self, key: &str) -> Option<&'a str> {
        self.attrs
            .iter()
            .find(|a| a.name.is_some_and(|n| n.eq_ignore_ascii_case(key)))
            .and_then(|a| match a.value {
                SvelteAttrValue::Static(s) => Some(s),
                _ => None,
            })
    }

    fn has_attr(&self, key: &str) -> bool {
        self.attrs
            .iter()
            .any(|a| a.name.is_some_and(|n| n.eq_ignore_ascii_case(key)))
    }
}

fn source_type_from_lang(lang: Option<&str>) -> SourceType {
    match lang.map(|l| l.trim().to_ascii_lowercase()).as_deref() {
        Some("ts") => SourceType::default().with_typescript(true),
        Some("tsx") => SourceType::default().with_typescript(true).with_jsx(true),
        Some("jsx") => SourceType::default().with_jsx(true),
        _ => SourceType::default().with_jsx(true),
    }
}

fn is_valid_svelte_component_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_uppercase() {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn parse_svelte_file(source: &str) -> ParsedSvelte<'_> {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut pos = 0usize;
    let mut template_items = Vec::new();
    let mut instance_script = None;
    let mut module_script = None;

    while pos < len {
        // HTML comments
        if bytes[pos..].starts_with(b"<!--") {
            pos += 4;
            if let Some(rel) = source[pos..].find("-->") {
                pos += rel + 3;
            } else {
                break;
            }
            continue;
        }

        // Curly brace tags & expressions
        if bytes[pos] == b'{' {
            if let Some(close_pos) = find_svelte_brace_end(source, pos + 1) {
                parse_svelte_curly_tag(source, pos + 1, close_pos, &mut template_items);
                pos = close_pos + 1;
            } else {
                pos += 1;
            }
            continue;
        }

        // Closing tag </...>
        if bytes[pos] == b'<' && pos + 1 < len && bytes[pos + 1] == b'/' {
            pos += 2;
            while pos < len && bytes[pos] != b'>' {
                pos += 1;
            }
            if pos < len {
                pos += 1;
            }
            continue;
        }

        // Opening tag <...>
        if bytes[pos] == b'<'
            && pos + 1 < len
            && bytes[pos + 1].is_ascii_alphabetic()
            && let Some(tag) = parse_svelte_open_tag(source, pos)
        {
            let tag_lower = tag.name.to_ascii_lowercase();

            if tag_lower == "script" && !tag.self_closing {
                let (content_end, close_end) = find_script_close(source, tag.end);
                let is_module = tag.has_attr("module")
                    || tag
                        .get_static_attr("context")
                        .is_some_and(|v| v.trim() == "module");
                let block = ScriptBlock {
                    content_start: tag.end,
                    content_end,
                    source_type: source_type_from_lang(tag.get_static_attr("lang")),
                };
                if is_module {
                    module_script = Some(block);
                } else {
                    instance_script = Some(block);
                }
                pos = close_end;
                continue;
            }

            if tag_lower == "style" && !tag.self_closing {
                let (_, close_end) = find_simple_close(source, tag.end, "style");
                pos = close_end;
                continue;
            }

            // Message component extraction (e.g. <FormattedMessage ... /> or <CustomMessage ... />)
            if is_valid_svelte_component_name(tag.name) {
                if let Some(synthetic_jsx) = build_message_component_jsx(&tag) {
                    template_items.push(SvelteTemplateItem::MessageComponent {
                        synthetic_jsx,
                        tag_start: tag.start,
                        tag_end: tag.end,
                    });
                }
            }

            // Attribute & directive expressions
            for attr in tag.attrs {
                match attr.value {
                    SvelteAttrValue::Expression { content, offset } => {
                        let trimmed = content.trim_start();
                        let trim_delta = content.len() - trimmed.len();
                        if let Some(rest) = trimmed.strip_prefix("...") {
                            template_items.push(SvelteTemplateItem::Expression {
                                content: rest,
                                offset: offset + trim_delta + 3,
                            });
                        } else {
                            template_items.push(SvelteTemplateItem::Expression { content, offset });
                        }
                    }
                    SvelteAttrValue::Interpolated(exprs) => {
                        for (content, offset) in exprs {
                            template_items.push(SvelteTemplateItem::Expression { content, offset });
                        }
                    }
                    SvelteAttrValue::Boolean | SvelteAttrValue::Static(_) => {}
                }
            }

            pos = tag.end;
            continue;
        }

        pos += 1;
    }

    ParsedSvelte {
        template_items,
        instance_script,
        module_script,
    }
}

fn build_message_component_jsx(tag: &SvelteOpenTag<'_>) -> Option<String> {
    let mut parts = Vec::new();
    for attr in &tag.attrs {
        let Some(name) = attr.name else {
            continue;
        };
        if !matches!(name, "id" | "defaultMessage" | "description") {
            continue;
        }
        let expr = match &attr.value {
            SvelteAttrValue::Static(s) => serde_json::to_string(s).ok(),
            SvelteAttrValue::Expression { content, .. } => Some((*content).to_string()),
            SvelteAttrValue::Boolean | SvelteAttrValue::Interpolated(_) => None,
        };
        if let Some(expr) = expr {
            parts.push(format!("{name}={{{expr}}}"));
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(format!("<{} {} />", tag.name, parts.join(" ")))
}

fn parse_svelte_curly_tag<'a>(
    source: &'a str,
    inner_start: usize,
    inner_end: usize,
    out: &mut Vec<SvelteTemplateItem<'a>>,
) {
    let raw = &source[inner_start..inner_end];
    let trimmed = raw.trim_start();
    let offset = inner_start + (raw.len() - trimmed.len());

    if trimmed.is_empty() {
        return;
    }

    // Closing tags {/if}, {/each}, {/await}, {/key}, {/snippet}
    if trimmed.starts_with('/') {
        return;
    }

    // Continuation tags {:else}, {:else if expr}, {:then ...}, {:catch ...}
    if let Some(after_colon) = trimmed.strip_prefix(':') {
        let rest = after_colon.trim_start();
        if let Some(after_else) = rest.strip_prefix("else")
            && after_else
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_whitespace())
        {
            let after_else_ws = after_else.trim_start();
            if let Some(after_if) = after_else_ws.strip_prefix("if")
                && after_if
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_whitespace() || c == '(')
            {
                let expr_start = inner_end - after_if.len();
                out.push(SvelteTemplateItem::Expression {
                    content: after_if,
                    offset: expr_start,
                });
            }
        }
        return;
    }

    // Block opening tags {#if}, {#each}, {#await}, {#key}, {#snippet}
    if let Some(after_hash) = trimmed.strip_prefix('#') {
        let rest = after_hash.trim_start();
        let rest_offset = inner_end - rest.len();
        if let Some(expr) = strip_keyword(rest, "if") {
            let expr_offset = rest_offset + (rest.len() - expr.len());
            out.push(SvelteTemplateItem::Expression {
                content: expr,
                offset: expr_offset,
            });
        } else if let Some(expr) = strip_keyword(rest, "key") {
            let expr_offset = rest_offset + (rest.len() - expr.len());
            out.push(SvelteTemplateItem::Expression {
                content: expr,
                offset: expr_offset,
            });
        } else if let Some(each_body) = strip_keyword(rest, "each") {
            let body_offset = rest_offset + (rest.len() - each_body.len());
            let (list_expr, rest_after_as) = split_top_level_keyword(each_body, "as");
            out.push(SvelteTemplateItem::Expression {
                content: list_expr,
                offset: body_offset,
            });
            // Optional keyed each: `{#each items as item (item.id)}`
            if let Some(after_as) = rest_after_as
                && let Some((key_expr, key_rel_offset)) = extract_trailing_paren_expr(after_as)
            {
                let after_as_offset = body_offset + (each_body.len() - after_as.len());
                out.push(SvelteTemplateItem::Expression {
                    content: key_expr,
                    offset: after_as_offset + key_rel_offset,
                });
            }
        } else if let Some(await_body) = strip_keyword(rest, "await") {
            let body_offset = rest_offset + (rest.len() - await_body.len());
            let (expr_before_then, _) = split_top_level_keyword(await_body, "then");
            let (expr, _) = split_top_level_keyword(expr_before_then, "catch");
            out.push(SvelteTemplateItem::Expression {
                content: expr,
                offset: body_offset,
            });
        }
        return;
    }

    // Special tags {@const ...}, {@html ...}, {@render ...}, {@debug ...}
    if let Some(after_at) = trimmed.strip_prefix('@') {
        let rest = after_at.trim_start();
        let rest_offset = inner_end - rest.len();
        if strip_keyword(rest, "const").is_some() {
            out.push(SvelteTemplateItem::ConstDeclaration {
                content: rest,
                offset: rest_offset,
            });
        } else if let Some(expr) = strip_keyword(rest, "html") {
            let expr_offset = rest_offset + (rest.len() - expr.len());
            out.push(SvelteTemplateItem::Expression {
                content: expr,
                offset: expr_offset,
            });
        } else if let Some(expr) = strip_keyword(rest, "render") {
            let expr_offset = rest_offset + (rest.len() - expr.len());
            out.push(SvelteTemplateItem::Expression {
                content: expr,
                offset: expr_offset,
            });
        }
        return;
    }

    // Regular expression tag `{expr}`
    out.push(SvelteTemplateItem::Expression {
        content: trimmed,
        offset,
    });
}

fn strip_keyword<'a>(s: &'a str, kw: &str) -> Option<&'a str> {
    let rest = s.strip_prefix(kw)?;
    if rest
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_whitespace() || c == '(' || c == '{' || c == '[')
    {
        Some(rest)
    } else {
        None
    }
}

fn split_top_level_keyword<'a>(s: &'a str, kw: &str) -> (&'a str, Option<&'a str>) {
    let bytes = s.as_bytes();
    let len = bytes.len();
    let mut pos = 0usize;
    let mut paren = 0usize;
    let mut brace = 0usize;
    let mut bracket = 0usize;

    while pos < len {
        match bytes[pos] {
            b'\'' | b'"' => {
                pos = skip_js_string(bytes, pos);
                continue;
            }
            b'`' => {
                pos = skip_js_template_literal(bytes, pos);
                continue;
            }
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
                let kw_end = kw_start + kw.len();
                if s[kw_start..].starts_with(kw)
                    && kw_end < len
                    && bytes[kw_end].is_ascii_whitespace()
                {
                    return (&s[..pos], Some(&s[kw_end..]));
                }
            }
            _ => {}
        }
        pos += 1;
    }

    (s, None)
}

fn extract_trailing_paren_expr(s: &str) -> Option<(&str, usize)> {
    let trimmed_end = s.trim_end();
    if !trimmed_end.ends_with(')') {
        return None;
    }
    let bytes = trimmed_end.as_bytes();
    let mut depth = 0usize;
    let mut i = bytes.len();
    while i > 0 {
        i -= 1;
        match bytes[i] {
            b')' => depth += 1,
            b'(' => {
                depth -= 1;
                if depth == 0 {
                    return Some((&trimmed_end[i + 1..bytes.len() - 1], i + 1));
                }
            }
            _ => {}
        }
    }
    None
}

fn parse_svelte_open_tag(source: &str, start: usize) -> Option<SvelteOpenTag<'_>> {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut pos = start + 1;
    let name_start = pos;
    while pos < len
        && (bytes[pos].is_ascii_alphanumeric()
            || matches!(bytes[pos], b'-' | b'_' | b':' | b'.' | b'$'))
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
            return Some(SvelteOpenTag {
                name,
                attrs,
                start,
                end: pos + 1,
                self_closing: false,
            });
        }
        if bytes[pos..].starts_with(b"/>") {
            return Some(SvelteOpenTag {
                name,
                attrs,
                start,
                end: pos + 2,
                self_closing: true,
            });
        }

        // Shorthand attribute `{prop}` or spread attribute `{...expr}`
        if bytes[pos] == b'{' {
            if let Some(close_pos) = find_svelte_brace_end(source, pos + 1) {
                attrs.push(SvelteAttr {
                    name: None,
                    value: SvelteAttrValue::Expression {
                        content: &source[pos + 1..close_pos],
                        offset: pos + 1,
                    },
                });
                pos = close_pos + 1;
                continue;
            }
            return None;
        }

        let attr_start = pos;
        while pos < len
            && !bytes[pos].is_ascii_whitespace()
            && !matches!(bytes[pos], b'=' | b'>' | b'/' | b'{')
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

        let mut value = SvelteAttrValue::Boolean;
        if pos < len && bytes[pos] == b'=' {
            pos += 1;
            while pos < len && bytes[pos].is_ascii_whitespace() {
                pos += 1;
            }
            if pos < len && bytes[pos] == b'{' {
                if let Some(close_pos) = find_svelte_brace_end(source, pos + 1) {
                    value = SvelteAttrValue::Expression {
                        content: &source[pos + 1..close_pos],
                        offset: pos + 1,
                    };
                    pos = close_pos + 1;
                } else {
                    return None;
                }
            } else if pos < len && (bytes[pos] == b'"' || bytes[pos] == b'\'') {
                let quote = bytes[pos];
                pos += 1;
                let val_start = pos;
                let mut interpolated = Vec::new();
                while pos < len && bytes[pos] != quote {
                    if bytes[pos] == b'{' {
                        if let Some(close_pos) = find_svelte_brace_end(source, pos + 1) {
                            interpolated.push((&source[pos + 1..close_pos], pos + 1));
                            pos = close_pos + 1;
                            continue;
                        }
                    }
                    pos += 1;
                }
                let val_end = pos;
                if pos < len {
                    pos += 1;
                }
                if interpolated.is_empty() {
                    value = SvelteAttrValue::Static(&source[val_start..val_end]);
                } else if interpolated.len() == 1
                    && interpolated[0].1 == val_start + 1
                    && interpolated[0].1 + interpolated[0].0.len() + 1 == val_end
                {
                    let (content, offset) = interpolated[0];
                    value = SvelteAttrValue::Expression { content, offset };
                } else {
                    value = SvelteAttrValue::Interpolated(interpolated);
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
                value = SvelteAttrValue::Static(&source[val_start..pos]);
            }
        }

        attrs.push(SvelteAttr {
            name: Some(attr_name),
            value,
        });
    }

    None
}

fn find_svelte_brace_end(source: &str, start: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut pos = start;
    let mut depth = 1usize;

    while pos < len {
        let b = bytes[pos];
        if b == b'\'' || b == b'"' {
            pos = skip_js_string(bytes, pos);
            continue;
        }
        if b == b'`' {
            pos = skip_js_template_literal(bytes, pos);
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
                return None;
            }
            continue;
        }
        if b == b'{' {
            depth += 1;
            pos += 1;
            continue;
        }
        if b == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some(pos);
            }
            pos += 1;
            continue;
        }
        pos += 1;
    }

    None
}

fn skip_js_string(bytes: &[u8], start: usize) -> usize {
    let quote = bytes[start];
    let mut pos = start + 1;
    while pos < bytes.len() {
        if bytes[pos] == b'\\' {
            pos += 2;
            continue;
        }
        if bytes[pos] == quote {
            return pos + 1;
        }
        pos += 1;
    }
    bytes.len()
}

fn skip_js_template_literal(bytes: &[u8], start: usize) -> usize {
    let mut pos = start + 1;
    let mut brace_depths: Vec<usize> = Vec::new();
    while pos < bytes.len() {
        let b = bytes[pos];
        if brace_depths.is_empty() {
            if b == b'\\' {
                pos += 2;
                continue;
            }
            if b == b'`' {
                return pos + 1;
            }
            if b == b'$' && pos + 1 < bytes.len() && bytes[pos + 1] == b'{' {
                brace_depths.push(0);
                pos += 2;
                continue;
            }
            pos += 1;
        } else {
            if b == b'\'' || b == b'"' {
                pos = skip_js_string(bytes, pos);
                continue;
            }
            if b == b'`' {
                pos = skip_js_template_literal(bytes, pos);
                continue;
            }
            if b == b'{' {
                *brace_depths.last_mut().unwrap() += 1;
                pos += 1;
                continue;
            }
            if b == b'}' {
                let d = brace_depths.last_mut().unwrap();
                if *d == 0 {
                    brace_depths.pop();
                } else {
                    *d -= 1;
                }
                pos += 1;
                continue;
            }
            pos += 1;
        }
    }
    bytes.len()
}

fn find_script_close(source: &str, start: usize) -> (usize, usize) {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut pos = start;

    while pos < len {
        let b = bytes[pos];
        if b == b'\'' || b == b'"' {
            pos = skip_js_string(bytes, pos);
            continue;
        }
        if b == b'`' {
            pos = skip_js_template_literal(bytes, pos);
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
