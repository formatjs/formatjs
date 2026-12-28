use crate::config::Settings;
use crate::diagnostic::{Fix, TextEdit};
use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};
use oxc_syntax::xml_entities::decode_entities;

/// Extracted FormatJS message descriptor values.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MessageDescriptor {
    pub id: Option<String>,
    pub default_message: Option<String>,
    pub description: Option<String>,
}

/// Source span and static-evaluation metadata for a single descriptor property
/// (either an `ObjectProperty` or a `JSXAttribute`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyInfo {
    /// Span of the entire property (`key: value` or `prop={value}` / `prop="value"`).
    pub prop_span: Span,
    /// Span of the value expression (including quotes for string literals / backticks for templates).
    pub value_span: Span,
    /// Whether the value is a static string literal or static template literal.
    pub is_static_string: bool,
    /// Evaluated static string value, if `is_static_string` is true.
    pub static_string: Option<String>,
    /// Whether the property value is a JSX attribute (`prop="..."` / `prop={...}`).
    pub is_jsx_attr: bool,
    /// Whether the value is an object expression (used for `description: { ... }`).
    pub is_object: bool,
}

/// Span metadata for a message descriptor node (`{ id, defaultMessage, description }` or `<FormattedMessage ... />`).
#[derive(Debug, Clone)]
pub struct MessageDescriptorNodeInfo {
    pub message: MessageDescriptor,
    /// Span of the message descriptor object or JSX opening element.
    pub message_node_span: Span,
    /// Span of the `id` property/attribute, if present.
    pub id_prop: Option<PropertyInfo>,
    /// Span of the `defaultMessage` property/attribute, if present.
    pub default_message_prop: Option<PropertyInfo>,
    /// Span of the `description` property/attribute, if present.
    pub description_prop: Option<PropertyInfo>,
    /// Whether this descriptor came from a JSX element (`<FormattedMessage ...>`).
    pub is_jsx: bool,
    /// Whether this descriptor came from a `defineMessage` / `defineMessages` declaration call.
    pub is_define_message: bool,
    /// Span of the `values` expression (2nd argument of `formatMessage(msg, values)` or `values={...}` JSX attr),
    /// along with any statically known keys if it is an object expression.
    pub values_info: Option<ValuesInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValuesInfo {
    pub span: Span,
    /// Static property keys if `values` is an `ObjectExpression` without spread properties.
    /// `None` if `values` is dynamic (identifier, call, has spread, etc.).
    pub static_keys: Option<Vec<String>>,
    /// Value expression spans for inline `ObjectProperty` entries (used by type-aware rules
    /// to inspect each property's un-widened TypeScript type).
    pub property_value_spans: Vec<Span>,
    /// Keys that are JSX/React element values (for `enforce-message-types` / tag checks).
    pub has_spread: bool,
}

/// Evaluate a static string expression (string literal, template literal without expressions,
/// or binary `+` concatenation of static strings).
pub fn get_static_string(expr: &Expression<'_>) -> Option<String> {
    match expr.without_parentheses() {
        Expression::StringLiteral(s) => Some(s.value.as_str()?.to_string()),
        Expression::TemplateLiteral(t) if t.expressions.is_empty() => {
            let mut out = String::new();
            for q in &t.quasis {
                if let Some(cooked) = &q.value.cooked {
                    out.push_str(cooked.as_str()?);
                } else {
                    out.push_str(q.value.raw.as_str());
                }
            }
            Some(out)
        }
        Expression::BinaryExpression(b) if b.operator == BinaryOperator::Addition => {
            let left = get_static_string(&b.left)?;
            let right = get_static_string(&b.right)?;
            Some(format!("{left}{right}"))
        }
        _ => None,
    }
}

/// Decode the HTML entities in the source text of a JSX attribute string, as JSX compilers do.
/// Returns `None` if the result has a lone surrogate.
pub fn decode_jsx_string(text: &str) -> Option<String> {
    let allocator = Allocator::default();
    let mut decoded = None;
    decode_entities(text, &mut decoded, text.len(), &allocator);
    match decoded {
        Some(decoded) => decoded.into_js_str().as_str().map(str::to_string),
        None => Some(text.to_string()),
    }
}

/// Extract static key name from an object `PropertyKey`.
pub fn get_property_key_name(key: &PropertyKey<'_>, computed: bool) -> Option<String> {
    match key {
        PropertyKey::StaticIdentifier(id) if !computed => Some(id.name.as_str().to_string()),
        PropertyKey::StringLiteral(s) => Some(s.value.as_str()?.to_string()),
        PropertyKey::NumericLiteral(n) => Some(n.value.to_string()),
        _ => None,
    }
}

/// Check whether a `CallExpression` is `intl.formatMessage(...)` or `formatMessage(...)`
/// (including optional `additionalFunctionNames` from settings).
pub fn is_intl_format_message_call(call: &CallExpression<'_>, settings: &Settings) -> bool {
    let callee = call.callee.without_parentheses();
    let name = match callee {
        Expression::Identifier(id) => Some(id.name.as_str()),
        Expression::StaticMemberExpression(m) => Some(m.property.name.as_str()),
        Expression::ComputedMemberExpression(m) => {
            if let Expression::StringLiteral(s) = &m.expression {
                s.value.as_str()
            } else {
                None
            }
        }
        Expression::ChainExpression(c) => match &c.expression {
            ChainElement::StaticMemberExpression(m) => Some(m.property.name.as_str()),
            _ => None,
        },
        _ => None,
    };
    let Some(name) = name else {
        return false;
    };
    if name == "formatMessage" || name == "$formatMessage" {
        return true;
    }
    settings.additional_function_names.iter().any(|f| f == name)
}

/// Check whether a `CallExpression` is `defineMessage(...)`.
pub fn is_define_message_call(call: &CallExpression<'_>) -> bool {
    match call.callee.without_parentheses() {
        Expression::Identifier(id) => id.name.as_str() == "defineMessage",
        Expression::StaticMemberExpression(m) => m.property.name.as_str() == "defineMessage",
        _ => false,
    }
}

/// Check whether a `CallExpression` is `defineMessages(...)`.
pub fn is_define_messages_call(call: &CallExpression<'_>) -> bool {
    match call.callee.without_parentheses() {
        Expression::Identifier(id) => id.name.as_str() == "defineMessages",
        Expression::StaticMemberExpression(m) => m.property.name.as_str() == "defineMessages",
        _ => false,
    }
}

/// Check whether a `JSXOpeningElement` is `<FormattedMessage ...>` or matches `additionalComponentNames`.
pub fn is_formatted_message_jsx(opening: &JSXOpeningElement<'_>, settings: &Settings) -> bool {
    let name = jsx_element_name_to_string(&opening.name);
    if name == "FormattedMessage" {
        return true;
    }
    settings
        .additional_component_names
        .iter()
        .any(|c| c == &name)
}

pub fn jsx_element_name_to_string(name: &JSXElementName<'_>) -> String {
    match name {
        JSXElementName::Identifier(id) => id.name.as_str().to_string(),
        JSXElementName::IdentifierReference(id) => id.name.as_str().to_string(),
        JSXElementName::NamespacedName(ns) => {
            format!("{}:{}", ns.namespace.name, ns.name.name)
        }
        JSXElementName::MemberExpression(m) => jsx_member_expr_to_string(m),
        JSXElementName::ThisExpression(_) => "this".to_string(),
    }
}

fn jsx_member_expr_to_string(m: &JSXMemberExpression<'_>) -> String {
    let obj = match &m.object {
        JSXMemberExpressionObject::IdentifierReference(id) => id.name.as_str().to_string(),
        JSXMemberExpressionObject::MemberExpression(inner) => jsx_member_expr_to_string(inner),
        JSXMemberExpressionObject::ThisExpression(_) => "this".to_string(),
    };
    format!("{obj}.{}", m.property.name)
}

pub fn extract_values_info(expr: &Expression<'_>) -> ValuesInfo {
    let inner = expr.without_parentheses();
    match inner {
        Expression::ObjectExpression(obj) => {
            let mut keys = Vec::new();
            let mut property_value_spans = Vec::new();
            let mut has_spread = false;
            for prop in &obj.properties {
                match prop {
                    ObjectPropertyKind::ObjectProperty(p) => {
                        property_value_spans.push(p.value.without_parentheses().span());
                        if let Some(k) = get_property_key_name(&p.key, false) {
                            keys.push(k);
                        } else {
                            has_spread = true;
                        }
                    }
                    ObjectPropertyKind::MethodProperty(m) => {
                        if let Some(k) = get_property_key_name(&m.key, false) {
                            keys.push(k);
                        } else {
                            has_spread = true;
                        }
                    }
                    ObjectPropertyKind::SpreadProperty(_) => {
                        has_spread = true;
                    }
                }
            }
            ValuesInfo {
                span: obj.span,
                static_keys: if has_spread { None } else { Some(keys) },
                property_value_spans,
                has_spread,
            }
        }
        _ => ValuesInfo {
            span: inner.span(),
            static_keys: None,
            property_value_spans: Vec::new(),
            has_spread: false,
        },
    }
}

/// Extract a `MessageDescriptorNodeInfo` from an `ObjectExpression` representing a single message descriptor.
pub fn extract_message_from_object(
    obj: &ObjectExpression<'_>,
    values_expr: Option<&Expression<'_>>,
    is_define_message: bool,
) -> MessageDescriptorNodeInfo {
    let mut info = MessageDescriptorNodeInfo {
        message: MessageDescriptor::default(),
        message_node_span: obj.span,
        id_prop: None,
        default_message_prop: None,
        description_prop: None,
        is_jsx: false,
        is_define_message,
        values_info: values_expr.map(extract_values_info),
    };

    for prop in &obj.properties {
        let ObjectPropertyKind::ObjectProperty(p) = prop else {
            continue;
        };
        let Some(key) = get_property_key_name(&p.key, false) else {
            continue;
        };
        let static_str = get_static_string(&p.value);
        let is_object = matches!(
            p.value.without_parentheses(),
            Expression::ObjectExpression(_)
        );
        let prop_info = PropertyInfo {
            prop_span: p.span,
            value_span: p.value.span(),
            is_static_string: static_str.is_some(),
            static_string: static_str.clone(),
            is_jsx_attr: false,
            is_object,
        };
        match key.as_str() {
            "id" => {
                info.message.id = static_str;
                info.id_prop = Some(prop_info);
            }
            "defaultMessage" => {
                info.message.default_message = static_str;
                info.default_message_prop = Some(prop_info);
            }
            "description" => {
                info.message.description = static_str;
                info.description_prop = Some(prop_info);
            }
            _ => {}
        }
    }

    info
}

/// Extract zero or more `MessageDescriptorNodeInfo`s from a `CallExpression`.
/// Handles `formatMessage(desc, values)`, `defineMessage(desc)`, and `defineMessages({ k: desc, ... })`.
pub fn extract_messages_from_call(
    call: &CallExpression<'_>,
    settings: &Settings,
) -> Vec<MessageDescriptorNodeInfo> {
    extract_messages_from_call_with_flag(
        call,
        settings,
        is_intl_format_message_call(call, settings),
    )
}

/// Like `extract_messages_from_call`, accepting a precomputed `is_format_message` flag (for
/// example when `tsrs` receiver/callee type resolution recognizes an aliased `IntlShape.formatMessage`).
pub fn extract_messages_from_call_with_flag(
    call: &CallExpression<'_>,
    settings: &Settings,
    is_format_message: bool,
) -> Vec<MessageDescriptorNodeInfo> {
    if is_format_message {
        let Some(first_arg) = call.arguments.first().and_then(|a| a.as_expression()) else {
            return Vec::new();
        };
        let Expression::ObjectExpression(obj) = first_arg.without_parentheses() else {
            return Vec::new();
        };
        let values_expr = call.arguments.get(1).and_then(|a| a.as_expression());
        return vec![extract_message_from_object(obj, values_expr, false)];
    }

    if settings.exclude_message_decl_calls {
        return Vec::new();
    }

    if is_define_message_call(call) {
        let Some(first_arg) = call.arguments.first().and_then(|a| a.as_expression()) else {
            return Vec::new();
        };
        let Expression::ObjectExpression(obj) = first_arg.without_parentheses() else {
            return Vec::new();
        };
        return vec![extract_message_from_object(obj, None, true)];
    }

    if is_define_messages_call(call) {
        let Some(first_arg) = call.arguments.first().and_then(|a| a.as_expression()) else {
            return Vec::new();
        };
        let Expression::ObjectExpression(outer) = first_arg.without_parentheses() else {
            return Vec::new();
        };
        let mut results = Vec::new();
        for prop in &outer.properties {
            let ObjectPropertyKind::ObjectProperty(p) = prop else {
                continue;
            };
            if let Expression::ObjectExpression(inner) = p.value.without_parentheses() {
                results.push(extract_message_from_object(inner, None, true));
            }
        }
        return results;
    }

    Vec::new()
}

/// Extract a `MessageDescriptorNodeInfo` from a `<FormattedMessage ... />` JSX opening element.
pub fn extract_message_from_jsx_opening(
    opening: &JSXOpeningElement<'_>,
    settings: &Settings,
) -> Option<MessageDescriptorNodeInfo> {
    if !is_formatted_message_jsx(opening, settings) {
        return None;
    }

    let mut info = MessageDescriptorNodeInfo {
        message: MessageDescriptor::default(),
        message_node_span: opening.span,
        id_prop: None,
        default_message_prop: None,
        description_prop: None,
        is_jsx: true,
        is_define_message: false,
        values_info: None,
    };

    let mut has_spread_attribute = false;
    for attr_item in &opening.attributes {
        let JSXAttributeItem::Attribute(attr) = attr_item else {
            has_spread_attribute = true;
            continue;
        };
        let JSXAttributeName::Identifier(ident) = &attr.name else {
            continue;
        };
        let key = ident.name.as_str();
        let Some(val) = &attr.value else {
            continue;
        };

        if key == "values" {
            if let JSXAttributeValue::ExpressionContainer(ec) = val
                && let Some(expr) = ec.expression.as_expression()
            {
                info.values_info = Some(extract_values_info(expr));
            }
            continue;
        }

        let (value_span, static_str, is_object) = match val {
            JSXAttributeValue::StringLiteral(s) => {
                (s.span, s.value.as_str().map(str::to_string), false)
            }
            JSXAttributeValue::ExpressionContainer(ec) => {
                if let Some(expr) = ec.expression.as_expression() {
                    let is_obj =
                        matches!(expr.without_parentheses(), Expression::ObjectExpression(_));
                    (expr.span(), get_static_string(expr), is_obj)
                } else {
                    (ec.span, None, false)
                }
            }
            _ => (val.span(), None, false),
        };

        let prop_info = PropertyInfo {
            prop_span: attr.span,
            value_span,
            is_static_string: static_str.is_some(),
            static_string: static_str.clone(),
            is_jsx_attr: true,
            is_object,
        };

        match key {
            "id" => {
                info.message.id = static_str;
                info.id_prop = Some(prop_info);
            }
            "defaultMessage" => {
                info.message.default_message = static_str;
                info.default_message_prop = Some(prop_info);
            }
            "description" => {
                info.message.description = static_str;
                info.description_prop = Some(prop_info);
            }
            _ => {}
        }
    }

    if info.default_message_prop.is_none()
        && info.description_prop.is_none()
        && info.id_prop.is_none()
        && has_spread_attribute
    {
        return None;
    }

    Some(info)
}

/// Build a `Fix` that replaces a string/template literal value span with a new message string,
/// matching `patchMessage` in `eslint-plugin-formatjs`: double quotes (`"`) for string literals
/// and backticks (`` ` ``) for template literals.
pub fn patch_message_fix(source: &str, prop: &PropertyInfo, new_message: &str) -> Option<Fix> {
    let value_span = prop.value_span;
    let start = value_span.start as usize;
    let end = value_span.end as usize;
    if start >= end
        || end > source.len()
        || !source.is_char_boundary(start)
        || !source.is_char_boundary(end)
    {
        return None;
    }
    let raw = &source[start..end];
    let orig_quote = raw.chars().next()?;
    let out_quote = match orig_quote {
        '\'' | '"' => '"',
        '`' => '`',
        _ => return None,
    };
    // `prop="..."` has no backslash escapes. `prop={"..."}` does, and ends before the closing brace.
    let escaped = if prop.is_jsx_attr && prop.prop_span.end == value_span.end {
        new_message.replace('"', "&quot;")
    } else {
        escape_for_quote(new_message, out_quote)
    };
    Some(Fix {
        edits: vec![TextEdit::new(
            value_span,
            format!("{out_quote}{escaped}{out_quote}"),
        )],
    })
}

fn escape_for_quote(s: &str, quote: char) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '$' if quote == '`' && chars.peek() == Some(&'{') => out.push_str("\\$"),
            '\n' if quote != '`' => out.push_str("\\n"),
            '\r' if quote != '`' => out.push_str("\\r"),
            '\t' if quote != '`' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out
}
