use crate::extractor::{
    MessageDescriptor, MessageExtraction, flatten_message_descriptors, normalize_whitespace,
};
use anyhow::Result;
use serde_json::Value;
use std::path::Path;

pub fn extract_messages_from_hbs_source(
    source_text: &str,
    file_path: &Path,
    extract_source_location: bool,
    preserve_whitespace: bool,
    flatten: bool,
    throws: bool,
) -> Result<Vec<MessageDescriptor>> {
    let extraction = extract_messages_from_hbs_source_with_diagnostics(
        source_text,
        file_path,
        extract_source_location,
        preserve_whitespace,
        flatten,
        throws,
    )?;
    for error in extraction.errors {
        eprintln!("{error}");
    }
    Ok(extraction.messages)
}

pub fn extract_messages_from_hbs_source_with_diagnostics(
    source_text: &str,
    file_path: &Path,
    extract_source_location: bool,
    preserve_whitespace: bool,
    flatten: bool,
    throws: bool,
) -> Result<MessageExtraction> {
    let messages = extract_messages_from_hbs_snippet(
        source_text,
        0,
        file_path,
        extract_source_location,
        preserve_whitespace,
    );
    flatten_message_descriptors(
        MessageExtraction {
            messages,
            errors: Vec::new(),
        },
        source_text,
        file_path,
        flatten,
        throws,
    )
}

pub(crate) fn extract_messages_from_hbs_snippet(
    source_text: &str,
    source_offset: usize,
    file_path: &Path,
    extract_source_location: bool,
    preserve_whitespace: bool,
) -> Vec<MessageDescriptor> {
    let mut parser = HbsParser {
        source: source_text,
        bytes: source_text.as_bytes(),
        pos: 0,
        source_offset,
        file_path,
        extract_source_location,
        preserve_whitespace,
        messages: Vec::new(),
    };
    parser.parse_template();
    parser.messages
}

enum HbsParam {
    StringLiteral(String),
    Other,
}

struct HbsParser<'a> {
    source: &'a str,
    bytes: &'a [u8],
    pos: usize,
    source_offset: usize,
    file_path: &'a Path,
    extract_source_location: bool,
    preserve_whitespace: bool,
    messages: Vec<MessageDescriptor>,
}

impl<'a> HbsParser<'a> {
    fn parse_template(&mut self) {
        let len = self.bytes.len();
        while self.pos < len {
            // Skip HTML comments <!-- ... -->
            if self.starts_with(b"<!--") {
                self.pos += 4;
                if let Some(rel) = self.source[self.pos..].find("-->") {
                    self.pos += rel + 3;
                } else {
                    self.pos = len;
                }
                continue;
            }

            // Skip escaped mustaches \{{ ... }}
            if self.starts_with(b"\\{{") {
                self.pos += 3;
                continue;
            }

            if self.starts_with(b"{{") {
                self.parse_mustache();
                continue;
            }

            self.pos += 1;
        }
    }

    fn parse_mustache(&mut self) {
        let mustache_start = self.pos;
        let is_triple = self.starts_with(b"{{{");
        self.pos += if is_triple { 3 } else { 2 };

        // Optional whitespace control '~'
        if self.peek() == Some(b'~') {
            self.pos += 1;
        }

        // Block comment {{!-- ... --}}
        if self.starts_with(b"!--") {
            self.pos += 3;
            if let Some(rel) = self.source[self.pos..].find("--}}") {
                self.pos += rel + 4;
            } else {
                self.pos = self.bytes.len();
            }
            return;
        }

        // Inline comment {{! ... }}
        if self.peek() == Some(b'!') {
            self.pos += 1;
            let close = if is_triple { "}}}" } else { "}}" };
            if let Some(rel) = self.source[self.pos..].find(close) {
                self.pos += rel + close.len();
            } else {
                self.pos = self.bytes.len();
            }
            return;
        }

        self.skip_whitespace();

        // Check for block open/close/partial/else prefixes
        let is_block_or_closing = matches!(self.peek(), Some(b'#' | b'/' | b'>' | b'^'));
        if is_block_or_closing {
            self.pos += 1;
            self.skip_whitespace();
        }

        let Some(path) = self.read_path() else {
            self.skip_to_mustache_close(is_triple);
            return;
        };

        let is_mustache_call = !is_block_or_closing && path != "else";
        let params = self.parse_call_args(false, is_triple);
        let mustache_end = self.pos;

        if is_mustache_call {
            self.maybe_record_message(&path, &params, mustache_start, mustache_end);
        }
    }

    fn parse_subexpression(&mut self) {
        let sub_start = self.pos;
        self.pos += 1; // consume '('
        self.skip_whitespace();

        let Some(path) = self.read_path() else {
            self.skip_to_subexpr_close();
            return;
        };

        let params = self.parse_call_args(true, false);
        let sub_end = self.pos;

        self.maybe_record_message(&path, &params, sub_start, sub_end);
    }

    fn parse_call_args(&mut self, in_subexpr: bool, is_triple: bool) -> Vec<HbsParam> {
        let mut params = Vec::new();

        while self.pos < self.bytes.len() {
            self.skip_whitespace();

            if in_subexpr {
                if self.peek() == Some(b')') {
                    self.pos += 1;
                    break;
                }
            } else if self.consume_mustache_close(is_triple) {
                break;
            }

            // Block params `as |...|` terminate argument parsing
            if self.starts_with(b"as")
                && self
                    .bytes
                    .get(self.pos + 2)
                    .is_some_and(|b| b.is_ascii_whitespace())
            {
                let saved = self.pos;
                self.pos += 2;
                self.skip_whitespace();
                if self.peek() == Some(b'|') {
                    self.skip_to_mustache_close(is_triple);
                    break;
                }
                self.pos = saved;
            }

            match self.peek() {
                Some(b'\'' | b'"') => {
                    let s = self.read_string_literal();
                    params.push(HbsParam::StringLiteral(s));
                }
                Some(b'(') => {
                    self.parse_subexpression();
                    params.push(HbsParam::Other);
                }
                Some(_) => {
                    let token_start = self.pos;
                    self.skip_bare_token(in_subexpr);
                    if self.pos == token_start {
                        self.pos += 1;
                        continue;
                    }
                    // Hash pair: `key=value`
                    if self.peek() == Some(b'=') {
                        self.pos += 1;
                        match self.peek() {
                            Some(b'\'' | b'"') => {
                                let _ = self.read_string_literal();
                            }
                            Some(b'(') => {
                                self.parse_subexpression();
                            }
                            Some(_) => {
                                self.skip_bare_token(in_subexpr);
                            }
                            None => {}
                        }
                    } else {
                        params.push(HbsParam::Other);
                    }
                }
                None => break,
            }
        }

        params
    }

    fn maybe_record_message(&mut self, path: &str, params: &[HbsParam], start: usize, end: usize) {
        if path != "format-message" && path != "formatMessage" {
            return;
        }
        let Some(HbsParam::StringLiteral(raw_msg)) = params.first() else {
            return;
        };

        let default_message = if self.preserve_whitespace {
            raw_msg.clone()
        } else {
            normalize_whitespace(raw_msg)
        };

        let description = match params.get(1) {
            Some(HbsParam::StringLiteral(raw_desc)) => {
                Some(Value::String(normalize_whitespace(raw_desc)))
            }
            _ => None,
        };

        let (file, loc_start, loc_end) = if self.extract_source_location {
            (
                Some(self.file_path.to_string_lossy().to_string()),
                Some((self.source_offset + start) as u32),
                Some((self.source_offset + end) as u32),
            )
        } else {
            (None, None, None)
        };

        self.messages.push(MessageDescriptor {
            id: None,
            default_message: Some(default_message),
            description,
            file,
            start: loc_start,
            end: loc_end,
            ..Default::default()
        });
    }

    fn read_path(&mut self) -> Option<String> {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if b.is_ascii_whitespace()
                || matches!(b, b'}' | b')' | b'(' | b'=' | b'~' | b'\'' | b'"' | b'|')
            {
                break;
            }
            self.pos += 1;
        }
        if self.pos > start {
            Some(self.source[start..self.pos].to_string())
        } else {
            None
        }
    }

    fn read_string_literal(&mut self) -> String {
        let quote = self.bytes[self.pos];
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == quote {
                self.pos += 1;
                break;
            }
            if b == b'\\' && self.pos + 1 < self.bytes.len() {
                self.pos += 1;
                let esc = self.bytes[self.pos];
                match esc {
                    b'n' => {
                        out.push('\n');
                        self.pos += 1;
                    }
                    b'r' => {
                        out.push('\r');
                        self.pos += 1;
                    }
                    b't' => {
                        out.push('\t');
                        self.pos += 1;
                    }
                    b'b' => {
                        out.push('\u{0008}');
                        self.pos += 1;
                    }
                    b'f' => {
                        out.push('\u{000C}');
                        self.pos += 1;
                    }
                    b'\\' => {
                        out.push('\\');
                        self.pos += 1;
                    }
                    b'\'' => {
                        out.push('\'');
                        self.pos += 1;
                    }
                    b'"' => {
                        out.push('"');
                        self.pos += 1;
                    }
                    b'u' if self.pos + 5 <= self.bytes.len() => {
                        let hex = &self.source[self.pos + 1..self.pos + 5];
                        if let Ok(code) = u32::from_str_radix(hex, 16)
                            && let Some(ch) = char::from_u32(code)
                        {
                            out.push(ch);
                            self.pos += 5;
                            continue;
                        }
                        out.push('u');
                        self.pos += 1;
                    }
                    _ => {
                        let ch = self.source[self.pos..].chars().next().unwrap();
                        out.push(ch);
                        self.pos += ch.len_utf8();
                    }
                }
                continue;
            }
            let ch = self.source[self.pos..].chars().next().unwrap();
            out.push(ch);
            self.pos += ch.len_utf8();
        }
        out
    }

    fn skip_bare_token(&mut self, in_subexpr: bool) {
        while let Some(b) = self.peek() {
            if b.is_ascii_whitespace()
                || b == b'='
                || b == b'('
                || b == b')'
                || (!in_subexpr && (b == b'}' || (b == b'~' && self.starts_with(b"~}}"))))
            {
                break;
            }
            self.pos += 1;
        }
    }

    fn consume_mustache_close(&mut self, is_triple: bool) -> bool {
        let saved = self.pos;
        if self.peek() == Some(b'~') {
            self.pos += 1;
        }
        if is_triple && self.starts_with(b"}}}") {
            self.pos += 3;
            return true;
        }
        if !is_triple && self.starts_with(b"}}") {
            self.pos += 2;
            return true;
        }
        self.pos = saved;
        false
    }

    fn skip_to_mustache_close(&mut self, is_triple: bool) {
        while self.pos < self.bytes.len() {
            if self.consume_mustache_close(is_triple) {
                return;
            }
            match self.peek() {
                Some(b'\'' | b'"') => {
                    let _ = self.read_string_literal();
                }
                _ => self.pos += 1,
            }
        }
    }

    fn skip_to_subexpr_close(&mut self) {
        let mut depth = 1usize;
        while self.pos < self.bytes.len() && depth > 0 {
            match self.peek() {
                Some(b'\'' | b'"') => {
                    let _ = self.read_string_literal();
                }
                Some(b'(') => {
                    depth += 1;
                    self.pos += 1;
                }
                Some(b')') => {
                    depth -= 1;
                    self.pos += 1;
                }
                _ => self.pos += 1,
            }
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(b) = self.peek() {
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn starts_with(&self, needle: &[u8]) -> bool {
        self.bytes[self.pos..].starts_with(needle)
    }
}
