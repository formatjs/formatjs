//! Source-to-source message transform used by `@formatjs/unplugin`.
//!
//! The transform has two steps so that callers can assign message IDs in between,
//! for example through a JavaScript callback:
//! [`collect_messages`] finds the descriptors, and [`print_messages`] rewrites them.
use std::cell::OnceCell;
use std::collections::HashSet;
use std::iter::Peekable;
use std::path::Path;
use std::str::Chars;

use anyhow::Result;
use formatjs_icu_messageformat_parser::{
    MessageFormatElement, Parser as IcuParser, ParserError, ParserOptions, print_ast,
    try_hoist_selectors,
};
use formatjs_linter::util::decode_jsx_string;
use oxc::ast_visit::{Visit, walk};
use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};

use crate::extractor::{extract_description_object, normalize_whitespace};
use crate::id_generator::IdGenerator;
use crate::static_evaluation::EvaluationContext;

const COMPONENT_NAMES: [&str; 1] = ["FormattedMessage"];
const FUNCTION_NAMES: [&str; 5] = [
    "formatMessage",
    "$t",
    "$formatMessage",
    "defineMessage",
    "defineMessages",
];
/// Compiled JSX: `_jsx(Component, props)`, `React.createElement(Component, props)`.
const JSX_RUNTIME_FUNCTIONS: [&str; 7] = [
    "jsx",
    "_jsx",
    "jsxs",
    "_jsxs",
    "jsxDEV",
    "_jsxDEV",
    "createElement",
];

#[derive(Debug, Clone, Default)]
pub struct TransformOptions {
    pub additional_component_names: Vec<String>,
    pub additional_function_names: Vec<String>,
    pub remove_default_message: bool,
    pub ast: bool,
    pub preserve_whitespace: bool,
    pub flatten: bool,
    pub source_map: bool,
}

#[derive(Debug, Clone)]
struct Field {
    /// Value as written in the source, before normalization.
    source_value: String,
    property: Span,
    value: Span,
    shorthand: bool,
}

#[derive(Debug, Clone)]
pub struct TransformMessage {
    pub id: Option<String>,
    /// Normalized, and flattened when requested.
    pub default_message: Option<String>,
    pub description: Option<serde_json::Value>,
    fields: Fields,
    /// Position right after the opening `{`, or the JSX element name and type arguments.
    insertion_point: u32,
    is_jsx: bool,
}

#[derive(Debug, Clone, Default)]
struct Fields {
    id: Option<Field>,
    default_message: Option<Field>,
    description: Option<Field>,
    description_value: Option<serde_json::Value>,
}

impl Fields {
    fn slot(&mut self, name: &str) -> Option<&mut Option<Field>> {
        match name {
            "id" => Some(&mut self.id),
            "defaultMessage" => Some(&mut self.default_message),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformOutput {
    pub code: String,
    /// Source map v3 `mappings`, in UTF-16 columns.
    pub mappings: Option<String>,
}

/// Find the message descriptors in `source`. `module_id` can have a query or a hash.
pub fn collect_messages(
    source: &str,
    module_id: &str,
    options: &TransformOptions,
) -> Result<Vec<TransformMessage>> {
    let filename = module_id
        .split_once(['?', '#'])
        .map_or(module_id, |(path, _)| path);
    let source_type = SourceType::from_path(filename)
        .unwrap_or_default()
        .with_module(true);
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, source_type).parse();
    let mut collector = MessageCollector {
        allocator: &allocator,
        program: &parsed.program,
        has_parse_errors: !parsed.diagnostics.is_empty(),
        filename,
        evaluation: OnceCell::new(),
        component_names: COMPONENT_NAMES
            .into_iter()
            .chain(
                options
                    .additional_component_names
                    .iter()
                    .map(String::as_str),
            )
            .collect(),
        function_names: FUNCTION_NAMES
            .into_iter()
            .chain(options.additional_function_names.iter().map(String::as_str))
            .collect(),
        options,
        messages: Vec::new(),
        error: None,
    };
    collector.visit_program(&parsed.program);
    match collector.error {
        Some(error) => Err(error),
        None => Ok(collector.messages),
    }
}

struct MessageCollector<'a, 'o> {
    allocator: &'a Allocator,
    program: &'a Program<'a>,
    has_parse_errors: bool,
    filename: &'o str,
    /// Most files only use literals, so build semantic data on demand.
    evaluation: OnceCell<EvaluationContext<'a>>,
    component_names: HashSet<&'o str>,
    function_names: HashSet<&'o str>,
    options: &'o TransformOptions,
    messages: Vec<TransformMessage>,
    error: Option<anyhow::Error>,
}

impl<'a> Visit<'a> for MessageCollector<'a, '_> {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        self.collect_call(call);
        walk::walk_call_expression(self, call);
    }

    fn visit_jsx_opening_element(&mut self, element: &JSXOpeningElement<'a>) {
        self.collect_jsx(element);
        walk::walk_jsx_opening_element(self, element);
    }
}

impl<'a> MessageCollector<'a, '_> {
    fn collect_call(&mut self, call: &CallExpression<'a>) {
        let Some(callee) = callee_name(&call.callee) else {
            return;
        };
        if JSX_RUNTIME_FUNCTIONS.contains(&callee)
            && let Some(Argument::Identifier(component)) = call.arguments.first()
            && self.component_names.contains(component.name.as_str())
            && let Some(props) = object_argument(call, 1)
        {
            self.collect_object(props);
        }
        if !self.function_names.contains(callee) {
            return;
        }
        let Some(argument) = object_argument(call, 0) else {
            return;
        };
        if callee == "defineMessages" {
            for property in &argument.properties {
                if let ObjectPropertyKind::ObjectProperty(property) = property
                    && let Some(descriptor) = as_object(&property.value)
                {
                    self.collect_object(descriptor);
                }
            }
        } else {
            self.collect_object(argument);
        }
    }

    fn collect_object(&mut self, object: &ObjectExpression<'a>) {
        let mut fields = Fields::default();
        for property in &object.properties {
            let ObjectPropertyKind::ObjectProperty(property) = property else {
                continue;
            };
            let Some(name) = property_name(&property.key) else {
                continue;
            };
            if name == "description" {
                let value = match unwrap_expression(&property.value) {
                    Expression::ObjectExpression(obj) => {
                        Some(serde_json::Value::Object(extract_description_object(obj)))
                    }
                    _ => self
                        .static_value(&property.value)
                        .map(serde_json::Value::String),
                };
                let Some(value) = value else {
                    continue;
                };
                fields.description_value = Some(value);
                fields.description = Some(Field {
                    source_value: String::new(),
                    property: property.span,
                    value: property.value.span(),
                    shorthand: property.shorthand,
                });
                continue;
            }
            let Some(slot) = fields.slot(name) else {
                continue;
            };
            let Some(source_value) = self.static_value(&property.value) else {
                continue;
            };
            *slot = Some(Field {
                source_value,
                property: property.span,
                value: property.value.span(),
                shorthand: property.shorthand,
            });
        }
        self.push_message(fields, object.span.start + 1, false);
    }

    fn collect_jsx(&mut self, element: &JSXOpeningElement<'a>) {
        let name = match &element.name {
            JSXElementName::Identifier(name) => name.name.as_str(),
            JSXElementName::IdentifierReference(name) => name.name.as_str(),
            _ => return,
        };
        if !self.component_names.contains(name) {
            return;
        }
        let mut fields = Fields::default();
        for attribute in &element.attributes {
            let JSXAttributeItem::Attribute(attribute) = attribute else {
                continue;
            };
            let JSXAttributeName::Identifier(name) = &attribute.name else {
                continue;
            };
            let name = name.name.as_str();
            let Some(value) = &attribute.value else {
                continue;
            };
            if name == "description" {
                let description_value = match value {
                    // The parser keeps entities, but the JSX compiler decodes them.
                    JSXAttributeValue::StringLiteral(literal) => literal
                        .value
                        .as_str()
                        .and_then(decode_jsx_string)
                        .map(serde_json::Value::String),
                    JSXAttributeValue::ExpressionContainer(container) => container
                        .expression
                        .as_expression()
                        .and_then(|expression| match unwrap_expression(expression) {
                            Expression::ObjectExpression(obj) => {
                                Some(serde_json::Value::Object(extract_description_object(obj)))
                            }
                            _ => self.static_value(expression).map(serde_json::Value::String),
                        }),
                    _ => None,
                };
                let Some(description_value) = description_value else {
                    continue;
                };
                fields.description_value = Some(description_value);
                fields.description = Some(Field {
                    source_value: String::new(),
                    property: attribute.span,
                    value: value.span(),
                    shorthand: false,
                });
                continue;
            }
            let Some(slot) = fields.slot(name) else {
                continue;
            };
            let source_value = match value {
                // The parser keeps entities, but the JSX compiler decodes them.
                JSXAttributeValue::StringLiteral(literal) => {
                    literal.value.as_str().and_then(decode_jsx_string)
                }
                JSXAttributeValue::ExpressionContainer(container) => container
                    .expression
                    .as_expression()
                    .and_then(|expression| self.static_value(expression)),
                _ => None,
            };
            let Some(source_value) = source_value else {
                continue;
            };
            *slot = Some(Field {
                source_value,
                property: attribute.span,
                value: value.span(),
                shorthand: false,
            });
        }
        // Insert after the type arguments, so the ID stays in place when the first
        // attribute is removed.
        let insertion_point = element
            .type_arguments
            .as_ref()
            .map_or(element.name.span().end, |arguments| arguments.span.end);
        self.push_message(fields, insertion_point, true);
    }

    fn push_message(&mut self, mut fields: Fields, insertion_point: u32, is_jsx: bool) {
        let value = |field: &Option<Field>| field.as_ref().map(|field| field.source_value.clone());
        let id = value(&fields.id);
        let mut default_message = value(&fields.default_message);
        if non_empty(&id).is_none() && non_empty(&default_message).is_none() {
            return;
        }
        if !self.options.preserve_whitespace {
            default_message = default_message.map(|message| normalize_whitespace(&message));
        }
        // Flatten before ID generation, like extraction does.
        if self.options.flatten
            && let Some(message) = &default_message
            && let Some(flattened) = flatten(message)
        {
            default_message = Some(flattened);
        }
        let description = fields.description_value.take();
        self.messages.push(TransformMessage {
            id,
            default_message,
            description,
            fields,
            insertion_point,
            is_jsx,
        });
    }

    fn static_value(&mut self, expression: &Expression<'a>) -> Option<String> {
        match unwrap_expression(expression) {
            // Lone surrogates cannot be UTF-8. Hash them as U+FFFD, like Node does.
            Expression::StringLiteral(literal) => Some(match literal.value.as_str() {
                Some(value) => value.to_owned(),
                None => String::from_utf16_lossy(&literal.value.encode_utf16().collect::<Vec<_>>()),
            }),
            Expression::NumericLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::RegExpLiteral(_)
            | Expression::ArrayExpression(_)
            | Expression::ObjectExpression(_) => None,
            expression => {
                if self.has_parse_errors {
                    self.error.get_or_insert_with(|| {
                        anyhow::anyhow!("Unable to parse {} for static evaluation", self.filename)
                    });
                    return None;
                }
                self.evaluation
                    .get_or_init(|| EvaluationContext::new(self.allocator, self.program))
                    .evaluate_string(expression)
            }
        }
    }
}

fn unwrap_expression<'e, 'a>(mut expression: &'e Expression<'a>) -> &'e Expression<'a> {
    loop {
        expression = match expression {
            Expression::ParenthesizedExpression(inner) => &inner.expression,
            Expression::TSAsExpression(inner) => &inner.expression,
            Expression::TSSatisfiesExpression(inner) => &inner.expression,
            Expression::TSTypeAssertion(inner) => &inner.expression,
            Expression::TSNonNullExpression(inner) => &inner.expression,
            _ => return expression,
        };
    }
}

fn as_object<'e, 'a>(expression: &'e Expression<'a>) -> Option<&'e ObjectExpression<'a>> {
    match unwrap_expression(expression) {
        Expression::ObjectExpression(object) => Some(object),
        _ => None,
    }
}

fn object_argument<'e, 'a>(
    call: &'e CallExpression<'a>,
    index: usize,
) -> Option<&'e ObjectExpression<'a>> {
    as_object(call.arguments.get(index)?.as_expression()?)
}

fn callee_name<'a>(callee: &Expression<'a>) -> Option<&'a str> {
    match callee {
        Expression::Identifier(identifier) => Some(identifier.name.as_str()),
        Expression::StaticMemberExpression(member) => Some(member.property.name.as_str()),
        _ => None,
    }
}

fn property_name<'a>(key: &PropertyKey<'a>) -> Option<&'a str> {
    match key {
        PropertyKey::StaticIdentifier(identifier) => Some(identifier.name.as_str()),
        PropertyKey::StaticStringLiteral(literal) | PropertyKey::StringLiteral(literal) => {
            literal.value.as_str()
        }
        _ => None,
    }
}

fn non_empty(value: &Option<String>) -> Option<&str> {
    value.as_deref().filter(|value| !value.is_empty())
}

fn parse_message(
    message: &str,
    capture_escapes: bool,
) -> Result<Vec<MessageFormatElement>, ParserError> {
    // Same defaults as `parse` in `@formatjs/icu-messageformat-parser`.
    let options = ParserOptions {
        requires_other_clause: true,
        should_parse_skeletons: true,
        capture_escapes,
        ..Default::default()
    };
    IcuParser::new(message, options.clone())
        .parse()
        // Errors only have their full span when the parser captures locations.
        .or_else(|_| {
            IcuParser::new(
                message,
                ParserOptions {
                    capture_location: true,
                    ..options
                },
            )
            .parse()
        })
}

fn flatten(message: &str) -> Option<String> {
    let ast = parse_message(message, true).ok()?;
    Some(print_ast(&try_hoist_selectors(ast).ok()?))
}

/// Generate an ID for each message that has a default message and no ID.
pub fn generate_ids(
    messages: &mut [TransformMessage],
    pattern: &str,
    module_id: &str,
) -> Result<()> {
    let generator = IdGenerator::new(pattern)?;
    for message in messages {
        if non_empty(&message.id).is_some() {
            continue;
        }
        let Some(default_message) = non_empty(&message.default_message) else {
            continue;
        };
        message.id = Some(generator.generate(
            Some(default_message),
            &message.description,
            Some(Path::new(module_id)),
        )?);
    }
    Ok(())
}

/// Rewrite the descriptors in `source`. Returns `None` when there is nothing to rewrite, and
/// an error when `ast` is set and a message is not valid ICU MessageFormat.
pub fn print_messages(
    source: &str,
    messages: &[TransformMessage],
    options: &TransformOptions,
) -> Result<Option<TransformOutput>, ParserError> {
    let mut edits = Vec::new();
    let mut found = false;
    for message in messages {
        let id = non_empty(&message.id);
        let default_message = non_empty(&message.default_message);
        if id.is_none() && default_message.is_none() {
            continue;
        }
        found = true;
        push_edits(source, message, id, default_message, options, &mut edits)?;
    }
    Ok(found.then(|| apply_edits(source, edits, options.source_map)))
}

fn push_edits(
    source: &str,
    message: &TransformMessage,
    id: Option<&str>,
    default_message: Option<&str>,
    options: &TransformOptions,
    edits: &mut Vec<Edit>,
) -> Result<(), ParserError> {
    let is_jsx = message.is_jsx;
    let remove = |field: &Field| {
        if is_jsx {
            jsx_attribute_removal(source, field)
        } else {
            object_property_removal(source, field)
        }
    };
    if let Some(id) = id {
        let value = if is_jsx {
            jsx_attribute_value(id)
        } else {
            json_string(id)
        };
        edits.push(match &message.fields.id {
            Some(field) => Edit::replace(field, "id", value),
            None => Edit::insert(
                message.insertion_point,
                if is_jsx {
                    format!(" id={value}")
                } else {
                    format!("id: {value}, ")
                },
            ),
        });
    }
    if let Some(field) = &message.fields.description {
        edits.push(remove(field));
    }
    let Some(field) = &message.fields.default_message else {
        return Ok(());
    };
    if options.remove_default_message {
        edits.push(remove(field));
    } else if let Some(default_message) = default_message {
        if options.ast {
            let ast = parse_message(default_message, false)?;
            let ast = serde_json::to_string(&ast).expect("message AST is always valid JSON");
            let value = if is_jsx { format!("{{{ast}}}") } else { ast };
            edits.push(Edit::replace(field, "defaultMessage", value));
        } else if !is_jsx && default_message != field.source_value {
            edits.push(Edit::replace(
                field,
                "defaultMessage",
                json_string(default_message),
            ));
        }
    }
    Ok(())
}

fn json_string(value: &str) -> String {
    serde_json::to_string(value).expect("strings are always valid JSON")
}

/// JSX strings have no backslash escapes, and they decode entities.
fn jsx_attribute_value(value: &str) -> String {
    let quoted = json_string(value);
    if quoted[1..quoted.len() - 1] == *value && !value.contains('&') {
        quoted
    } else {
        format!("{{{quoted}}}")
    }
}

/// Matches `\s` in JavaScript regular expressions.
fn is_js_whitespace(character: char) -> bool {
    character == '\u{feff}' || (character.is_whitespace() && character != '\u{85}')
}

/// Position after the comma that follows `position`, skipping whitespace and comments.
fn after_trailing_comma(source: &str, position: usize) -> Option<usize> {
    let mut rest = &source[position..];
    loop {
        rest = rest.trim_start_matches(is_js_whitespace);
        rest = if let Some(comment) = rest.strip_prefix("//") {
            comment.split_once('\n')?.1
        } else if let Some(comment) = rest.strip_prefix("/*") {
            comment.split_once("*/")?.1
        } else {
            return Some(source.len() - rest.strip_prefix(',')?.len());
        };
    }
}

fn skip_blanks(source: &str, position: usize) -> usize {
    source.len() - source[position..].trim_start_matches([' ', '\t']).len()
}

fn object_property_removal(source: &str, field: &Field) -> Edit {
    let mut end = skip_blanks(source, field.value.end as usize);
    if let Some(after_comma) = after_trailing_comma(source, end) {
        end = skip_blanks(source, after_comma);
        let rest = &source[end..];
        if rest.starts_with("\r\n") {
            end += 2;
        } else if rest.starts_with(['\n', '\r']) {
            end += 1;
        }
    }
    let property_start = field.property.start as usize;
    let before = source[..property_start].trim_end_matches([' ', '\t']);
    let start = if before.ends_with(['\n', ',']) {
        before.len()
    } else {
        property_start
    };
    Edit::remove(start, end)
}

/// Keeps the whitespace after the attribute, which separates it from the next one.
fn jsx_attribute_removal(source: &str, field: &Field) -> Edit {
    let end = field.value.end as usize;
    let mut before = source[..field.property.start as usize].trim_end_matches([' ', '\t']);
    // Remove the whole line. Keep the newline when more code follows, as a comment may end at it.
    if source[skip_blanks(source, end)..].starts_with(['\n', '\r']) {
        before = before.strip_suffix('\n').unwrap_or(before);
        before = before.strip_suffix('\r').unwrap_or(before);
    }
    Edit::remove(before.len(), end)
}

#[derive(Debug)]
struct Edit {
    start: usize,
    end: usize,
    text: String,
}

impl Edit {
    fn insert(position: u32, text: String) -> Self {
        let position = position as usize;
        Self {
            start: position,
            end: position,
            text,
        }
    }

    fn remove(start: usize, end: usize) -> Self {
        Self {
            start,
            end,
            text: String::new(),
        }
    }

    fn replace(field: &Field, name: &str, value: String) -> Self {
        Self {
            start: field.value.start as usize,
            end: field.value.end as usize,
            text: if field.shorthand {
                format!("{name}: {value}")
            } else {
                value
            },
        }
    }
}

/// Removals can overlap each other. Insertions come first at a shared position.
fn apply_edits(source: &str, mut edits: Vec<Edit>, source_map: bool) -> TransformOutput {
    edits.sort_by_key(|edit| (edit.start, edit.end));
    let mut code = String::with_capacity(source.len() + source.len() / 8);
    let mut mappings = source_map.then(|| Mappings::new(source.len()));
    let mut cursor = 0;
    for edit in &edits {
        // A constant expression can contain another descriptor: `true ? 'a' : $t({...})`.
        if edit.start < cursor && !edit.text.is_empty() {
            continue;
        }
        if edit.start > cursor {
            let kept = &source[cursor..edit.start];
            code.push_str(kept);
            if let Some(mappings) = &mut mappings {
                mappings.keep(kept);
            }
            cursor = edit.start;
        }
        code.push_str(&edit.text);
        if let Some(mappings) = &mut mappings {
            mappings.add_text(&edit.text, edit.end > edit.start);
            if edit.end > cursor {
                mappings.skip_source(&source[cursor..edit.end]);
            }
        }
        cursor = cursor.max(edit.end);
    }
    let kept = &source[cursor..];
    code.push_str(kept);
    TransformOutput {
        code,
        mappings: mappings.map(|mut mappings| {
            mappings.keep(kept);
            mappings.output
        }),
    }
}

#[derive(Default, Clone, Copy)]
struct Position {
    line: u32,
    column: u32,
}

/// Source map v3 mappings with one segment per word and per other character. Columns are UTF-16.
struct Mappings {
    output: String,
    generated_column: u32,
    source: Position,
    previous_generated_column: u32,
    previous_source: Position,
    line_has_segment: bool,
}

impl Mappings {
    fn new(source_length: usize) -> Self {
        Self {
            output: String::with_capacity(source_length * 3),
            generated_column: 0,
            source: Position::default(),
            previous_generated_column: 0,
            previous_source: Position::default(),
            line_has_segment: false,
        }
    }

    fn push_segment(&mut self) {
        if self.line_has_segment {
            self.output.push(',');
        }
        self.line_has_segment = true;
        push_vlq(
            &mut self.output,
            self.generated_column,
            self.previous_generated_column,
        );
        // There is only one source, so its index never changes.
        self.output.push('A');
        push_vlq(
            &mut self.output,
            self.source.line,
            self.previous_source.line,
        );
        push_vlq(
            &mut self.output,
            self.source.column,
            self.previous_source.column,
        );
        self.previous_generated_column = self.generated_column;
        self.previous_source = self.source;
    }

    fn keep(&mut self, text: &str) {
        let mut in_word = false;
        let mut characters = text.chars().peekable();
        while let Some(character) = characters.next() {
            if ends_line(character, &mut characters) {
                self.source.line += 1;
                self.source.column = 0;
                self.next_generated_line();
                in_word = false;
                continue;
            }
            let is_word = character.is_ascii_alphanumeric() || character == '_';
            // Both halves of a surrogate pair get a segment.
            for _ in 0..character.len_utf16() {
                if !(is_word && in_word) {
                    self.push_segment();
                }
                self.source.column += 1;
                self.generated_column += 1;
            }
            in_word = is_word;
        }
    }

    fn next_generated_line(&mut self) {
        self.output.push(';');
        self.generated_column = 0;
        self.previous_generated_column = 0;
        self.line_has_segment = false;
    }

    /// Text that replaces source maps to the start of what it replaced, on each of its lines.
    fn add_text(&mut self, text: &str, replaces_source: bool) {
        let mut at_line_start = true;
        let mut characters = text.chars().peekable();
        while let Some(character) = characters.next() {
            if at_line_start && replaces_source {
                self.push_segment();
            }
            at_line_start = ends_line(character, &mut characters);
            if at_line_start {
                self.next_generated_line();
            } else {
                self.generated_column += character.len_utf16() as u32;
            }
        }
    }

    fn skip_source(&mut self, text: &str) {
        let mut characters = text.chars().peekable();
        while let Some(character) = characters.next() {
            if ends_line(character, &mut characters) {
                self.source.line += 1;
                self.source.column = 0;
            } else {
                self.source.column += character.len_utf16() as u32;
            }
        }
    }
}

/// Whether `character` ends a line in ECMAScript. Consumes the line feed of a `\r\n` pair.
fn ends_line(character: char, rest: &mut Peekable<Chars>) -> bool {
    if character == '\r' {
        rest.next_if_eq(&'\n');
    }
    matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn push_vlq(output: &mut String, value: u32, previous: u32) {
    const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let delta = i64::from(value) - i64::from(previous);
    let mut rest = (delta.unsigned_abs() << 1) | u64::from(delta < 0);
    loop {
        let digit = (rest & 31) as usize;
        rest >>= 5;
        output.push(BASE64[if rest > 0 { digit | 32 } else { digit }] as char);
        if rest == 0 {
            return;
        }
    }
}
