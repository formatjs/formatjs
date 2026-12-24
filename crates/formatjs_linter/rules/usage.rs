//! Syntactic classification of how an expression's value is consumed.
//!
//! Type-aware rules know *what* a value is, but not whether a person ever reads it. The helpers
//! here inspect enclosing AST nodes to answer that. They deliberately stop at variable and function
//! boundaries: a consumer that is not part of the same expression is unknown.

use crate::config::Settings;
use crate::util::{
    is_formatted_message_jsx, is_intl_format_message_call, jsx_element_name_to_string,
};
use oxc_ast::AstKind;
use oxc_ast::ast::{
    Argument, AssignmentTarget, CallExpression, Expression, JSXAttributeName, JSXElementName,
};
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::{BinaryOperator, UnaryOperator};

/// Attributes whose value is shown or announced to people.
const HUMAN_READABLE_ATTRIBUTES: &[&str] = &[
    "alt",
    "aria-description",
    "aria-label",
    "aria-placeholder",
    "aria-roledescription",
    "aria-valuetext",
    "content",
    "label",
    "placeholder",
    "summary",
    "title",
];

/// String methods that return an edited copy of their receiver.
const TEXT_METHODS: &[&str] = &[
    "concat",
    "join",
    "padEnd",
    "padStart",
    "replace",
    "replaceAll",
    "slice",
    "toString",
    "trim",
];

const DEEP_EQUALITY_FUNCTIONS: &[&str] = &[
    "deepEqual",
    "deepStrictEqual",
    "dequal",
    "isEqual",
    "notDeepEqual",
    "notDeepStrictEqual",
    "toEqual",
    "toStrictEqual",
];

fn is_transparent(kind: &AstKind<'_>) -> bool {
    matches!(
        kind,
        AstKind::ParenthesizedExpression(_)
            | AstKind::TSAsExpression(_)
            | AstKind::TSSatisfiesExpression(_)
            | AstKind::TSNonNullExpression(_)
            | AstKind::TSTypeAssertion(_)
            | AstKind::ChainExpression(_)
    )
}

/// Name of the function or method being called: `foo` for both `foo()` and `obj.foo()`.
fn callee_name<'r>(call: &'r CallExpression<'_>) -> Option<&'r str> {
    match call.callee.get_inner_expression() {
        Expression::Identifier(id) => Some(id.name.as_str()),
        Expression::StaticMemberExpression(member) => Some(member.property.name.as_str()),
        _ => None,
    }
}

/// `true` if `call` is `object.method(...)` where `object` is a plain identifier.
fn is_static_call(call: &CallExpression<'_>, object: &str, method: Option<&str>) -> bool {
    matches!(
        call.callee.get_inner_expression(),
        Expression::StaticMemberExpression(member)
            if matches!(&member.object, Expression::Identifier(id) if id.name == object)
                && method.is_none_or(|method| member.property.name == method)
    )
}

fn is_argument(call: &CallExpression<'_>, child: Span) -> bool {
    call.arguments.iter().any(|arg| arg.span() == child)
}

/// Walks outward from an expression, innermost ancestor first.
struct Outward<'s, 'a> {
    ancestors: &'s [AstKind<'a>],
    child: Span,
}

impl<'s, 'a> Outward<'s, 'a> {
    fn new(ancestors: &'s [AstKind<'a>], child: Span) -> Self {
        Self { ancestors, child }
    }

    /// Returns the next non-transparent ancestor and the span of its child we came from.
    fn next(&mut self) -> Option<(AstKind<'a>, Span)> {
        while let Some((kind, rest)) = self.ancestors.split_last() {
            self.ancestors = rest;
            let child = std::mem::replace(&mut self.child, kind.span());
            if !is_transparent(kind) {
                return Some((*kind, child));
            }
        }
        None
    }

    /// If the value is the receiver of a method call (`value.method(...)`), advance past the
    /// call and return it.
    fn method_call(&mut self, member: AstKind<'a>, child: Span) -> Option<&'a CallExpression<'a>> {
        let AstKind::StaticMemberExpression(member) = member else {
            return None;
        };
        if member.object.span() != child {
            return None;
        }
        match self.next()? {
            (AstKind::CallExpression(call), callee) if call.callee.span() == callee => Some(call),
            _ => None,
        }
    }
}

fn is_equality(operator: BinaryOperator) -> bool {
    matches!(
        operator,
        BinaryOperator::Equality
            | BinaryOperator::Inequality
            | BinaryOperator::StrictEquality
            | BinaryOperator::StrictInequality
    )
}

/// `true` when a formatted number visibly reaches a person in the same expression: rendered as
/// JSX text, passed to an attribute people read, interpolated into a message, or written to the
/// DOM as text.
///
/// Everything else counts as not displayed. Listing the ways a program can consume a number (CSS,
/// SVG, canvas, rounding, ...) is open-ended, while the ways to show one are few.
pub(crate) fn is_displayed_text(
    ancestors: &[AstKind<'_>],
    span: Span,
    settings: &Settings,
) -> bool {
    let mut outward = Outward::new(ancestors, span);
    // Set while the text is parsed back into a number. Messages and components can still format a
    // number, but JSX prints it as is.
    let mut is_number = false;
    let mut is_message_value = false;
    while let Some((kind, child)) = outward.next() {
        match kind {
            AstKind::UnaryExpression(unary) => {
                if !matches!(
                    unary.operator,
                    UnaryOperator::UnaryPlus | UnaryOperator::UnaryNegation
                ) {
                    return false;
                }
                is_number = true;
            }
            AstKind::BinaryExpression(binary) => {
                if binary.operator != BinaryOperator::Addition {
                    return false;
                }
            }
            AstKind::ConditionalExpression(cond) => {
                if cond.test.span() == child {
                    return false;
                }
            }
            AstKind::TemplateLiteral(_) => is_number = false,
            AstKind::LogicalExpression(_) | AstKind::ArrayExpression(_) => {}
            // `values.map((value) => value.toFixed(1)).join(' / ')`
            AstKind::ArrowFunctionExpression(_) => match outward.next() {
                Some((AstKind::CallExpression(call), arrow))
                    if is_argument(call, arrow)
                        && matches!(callee_name(call), Some("map" | "flatMap")) => {}
                _ => return false,
            },
            AstKind::StaticMemberExpression(_) => match outward.method_call(kind, child) {
                Some(call)
                    if callee_name(call).is_some_and(|name| TEXT_METHODS.contains(&name)) => {}
                _ => return false,
            },
            AstKind::ObjectProperty(property) => {
                if property.value.span() != child {
                    return false;
                }
                is_message_value = true;
            }
            AstKind::ObjectExpression(_) => {}
            AstKind::CallExpression(call) => {
                if !is_argument(call, child) {
                    return false;
                }
                if is_number_parser(call) {
                    is_number = true;
                    continue;
                }
                if is_number {
                    return false;
                }
                return if is_message_value {
                    is_intl_format_message_call(call, settings)
                } else {
                    is_readable_attribute_setter(call)
                };
            }
            AstKind::AssignmentExpression(assign) => {
                return assign.right.span() == child
                    && matches!(
                        &assign.left,
                        AssignmentTarget::StaticMemberExpression(member)
                            if matches!(
                                member.property.name.as_str(),
                                "innerText" | "textContent"
                            )
                    );
            }
            AstKind::JSXExpressionContainer(_) => {
                return match outward.next() {
                    Some((AstKind::JSXFragment(_), _)) => true,
                    Some((AstKind::JSXElement(element), _)) => {
                        jsx_element_name_to_string(&element.opening_element.name) != "style"
                    }
                    Some((AstKind::JSXAttribute(attr), _)) => {
                        let JSXAttributeName::Identifier(name) = &attr.name else {
                            return false;
                        };
                        let Some((AstKind::JSXOpeningElement(opening), _)) = outward.next() else {
                            return false;
                        };
                        let name = name.name.as_str();
                        if is_number {
                            return false;
                        }
                        if is_message_value {
                            return name == "values" && is_formatted_message_jsx(opening, settings);
                        }
                        // `<input value>` and `<progress value>` need a machine-readable number.
                        HUMAN_READABLE_ATTRIBUTES.contains(&name)
                            || (name == "value"
                                && !matches!(opening.name, JSXElementName::Identifier(_)))
                    }
                    _ => false,
                };
            }
            _ => return false,
        }
    }
    false
}

fn is_number_parser(call: &CallExpression<'_>) -> bool {
    match call.callee.get_inner_expression() {
        Expression::Identifier(id) => {
            matches!(id.name.as_str(), "Number" | "parseFloat" | "parseInt")
        }
        _ => {
            is_static_call(call, "Number", Some("parseFloat"))
                || is_static_call(call, "Number", Some("parseInt"))
        }
    }
}

/// `element.setAttribute('aria-label', ...)` for attributes that people read.
fn is_readable_attribute_setter(call: &CallExpression<'_>) -> bool {
    callee_name(call) == Some("setAttribute")
        && matches!(
            call.arguments.first(),
            Some(Argument::StringLiteral(name))
                if HUMAN_READABLE_ATTRIBUTES.iter().any(|attr| name.value == *attr)
        )
}

/// `true` when the order of a sorted array only has to be stable, not alphabetical: it is
/// serialized, joined into a key, or compared with another array.
pub(crate) fn is_canonical_order(ancestors: &[AstKind<'_>], span: Span) -> bool {
    let mut outward = Outward::new(ancestors, span);
    while let Some((kind, child)) = outward.next() {
        match kind {
            AstKind::SpreadElement(_)
            | AstKind::ArrayExpression(_)
            | AstKind::ObjectExpression(_)
            | AstKind::ObjectProperty(_)
            | AstKind::LogicalExpression(_) => {}
            AstKind::ConditionalExpression(cond) => {
                if cond.test.span() == child {
                    return false;
                }
            }
            AstKind::StaticMemberExpression(_) => {
                let Some(call) = outward.method_call(kind, child) else {
                    return false;
                };
                match callee_name(call) {
                    Some("every" | "includes" | "some") => return true,
                    Some("join") => return is_key_separator(call.arguments.first()),
                    Some("filter" | "flatMap" | "map" | "slice") => {}
                    _ => return false,
                }
            }
            AstKind::CallExpression(call) => {
                return is_argument(call, child)
                    && (is_static_call(call, "JSON", Some("stringify"))
                        || is_static_call(call, "console", None)
                        || is_static_call(call, "expect", None)
                        || callee_name(call).is_some_and(|name| {
                            name == "expect" || DEEP_EQUALITY_FUNCTIONS.contains(&name)
                        }));
            }
            _ => return false,
        }
    }
    false
}

/// Lists for people are joined with a space or a line break, and rendered markup with an empty
/// string; keys are not.
fn is_key_separator(separator: Option<&Argument<'_>>) -> bool {
    match separator {
        None => true,
        Some(Argument::StringLiteral(text)) => text
            .value
            .as_str()
            .is_some_and(|text| !text.is_empty() && !text.contains(char::is_whitespace)),
        _ => false,
    }
}

/// `true` when `expr` lists identifiers rather than text for people: object keys or file names,
/// optionally narrowed with `filter` / `slice`.
pub(crate) fn is_identifier_list(expr: &Expression<'_>) -> bool {
    match expr.get_inner_expression() {
        Expression::AwaitExpression(awaited) => is_identifier_list(&awaited.argument),
        Expression::CallExpression(call) => {
            if is_static_call(call, "Object", Some("keys"))
                || is_static_call(call, "Object", Some("getOwnPropertyNames"))
            {
                return true;
            }
            match callee_name(call) {
                Some("readdir" | "readdirSync") => true,
                Some("filter" | "slice") => matches!(
                    call.callee.get_inner_expression(),
                    Expression::StaticMemberExpression(member)
                        if is_identifier_list(&member.object)
                ),
                _ => false,
            }
        }
        _ => false,
    }
}

/// `true` when a string is only searched, compared, or logged, never displayed.
pub(crate) fn is_match_text(ancestors: &[AstKind<'_>], span: Span) -> bool {
    let mut outward = Outward::new(ancestors, span);
    while let Some((kind, child)) = outward.next() {
        match kind {
            AstKind::BinaryExpression(binary) => return is_equality(binary.operator),
            AstKind::StaticMemberExpression(_) => {
                let Some(call) = outward.method_call(kind, child) else {
                    return false;
                };
                match callee_name(call) {
                    Some(
                        "endsWith" | "includes" | "indexOf" | "match" | "search" | "startsWith",
                    ) => return true,
                    Some(
                        "normalize" | "toLocaleLowerCase" | "toLocaleUpperCase" | "toLowerCase"
                        | "toUpperCase" | "trim",
                    ) => {}
                    _ => return false,
                }
            }
            AstKind::CallExpression(call) => {
                return is_argument(call, child)
                    && (is_static_call(call, "console", None)
                        || callee_name(call) == Some("test"));
            }
            _ => return false,
        }
    }
    false
}
