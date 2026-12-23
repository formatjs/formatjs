//! Syntactic classification of how an expression's value is consumed.
//!
//! Type-aware rules know *what* a value is, but not whether a person ever reads it. The helpers
//! here inspect enclosing AST nodes so rules can skip values that only machines consume, such as
//! CSS, SVG path data, cache keys, and equality checks. They deliberately stop at variable and
//! function boundaries: when the consumer is not visible in the same expression, the caller keeps
//! reporting.

use oxc_ast::AstKind;
use oxc_ast::ast::{
    Argument, AssignmentTarget, CallExpression, Expression, JSXAttributeName, JSXElementName,
    TemplateLiteral,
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
    "value",
];

/// Attributes that hold CSS or SVG geometry on both DOM elements and wrapper components.
const GEOMETRY_ATTRIBUTES: &[&str] = &[
    "d",
    "points",
    "strokeDasharray",
    "strokeDashoffset",
    "style",
    "transform",
    "viewBox",
];

const CSS_FUNCTIONS: &[&str] = &[
    "blur",
    "brightness",
    "calc",
    "circle",
    "clamp",
    "color-mix",
    "conic-gradient",
    "contrast",
    "cubic-bezier",
    "drop-shadow",
    "ellipse",
    "grayscale",
    "hsl",
    "hsla",
    "hwb",
    "inset",
    "lab",
    "lch",
    "linear-gradient",
    "matrix",
    "matrix3d",
    "oklab",
    "oklch",
    "opacity",
    "perspective",
    "polygon",
    "radial-gradient",
    "rgb",
    "rgba",
    "rotate",
    "rotate3d",
    "rotateX",
    "rotateY",
    "rotateZ",
    "saturate",
    "scale",
    "scale3d",
    "scaleX",
    "scaleY",
    "scaleZ",
    "skew",
    "skewX",
    "skewY",
    "translate",
    "translate3d",
    "translateX",
    "translateY",
    "translateZ",
];

const CSS_UNITS: &[&str] = &[
    "px", "rem", "em", "vh", "vw", "dvh", "dvw", "svh", "svw", "lvh", "lvw", "vmin", "vmax", "cqw",
    "cqh", "deg", "turn",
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

/// `true` when a formatted number is not read by a person: it is converted back to a number,
/// compared, logged, or ends up in CSS or SVG geometry.
pub(crate) fn is_machine_number(ancestors: &[AstKind<'_>], span: Span) -> bool {
    let mut outward = Outward::new(ancestors, span);
    let mut direct = true;
    while let Some((kind, child)) = outward.next() {
        let was_direct = std::mem::replace(&mut direct, false);
        match kind {
            AstKind::UnaryExpression(unary) => {
                return was_direct
                    && matches!(
                        unary.operator,
                        UnaryOperator::UnaryPlus | UnaryOperator::UnaryNegation
                    )
                    && !is_rendered_as_text(outward);
            }
            AstKind::BinaryExpression(binary) => {
                if binary.operator != BinaryOperator::Addition {
                    return is_equality(binary.operator);
                }
            }
            AstKind::ConditionalExpression(cond) => {
                if cond.test.span() == child {
                    return false;
                }
            }
            AstKind::TemplateLiteral(template) => {
                if is_css_or_svg_placeholder(template, child) {
                    return true;
                }
            }
            AstKind::LogicalExpression(_)
            | AstKind::ArrayExpression(_)
            | AstKind::ObjectExpression(_)
            | AstKind::JSXExpressionContainer(_) => {}
            AstKind::ObjectProperty(property) => {
                if property.value.span() != child {
                    return false;
                }
            }
            // `points.map((p) => p.x.toFixed(1)).join(' ')`
            AstKind::ArrowFunctionExpression(_) => match outward.next() {
                Some((AstKind::CallExpression(call), arrow))
                    if is_argument(call, arrow)
                        && matches!(callee_name(call), Some("map" | "flatMap")) => {}
                _ => return false,
            },
            AstKind::StaticMemberExpression(_) => match outward.method_call(kind, child) {
                Some(call) if callee_name(call) == Some("join") => {}
                _ => return false,
            },
            AstKind::CallExpression(call) => {
                if !is_argument(call, child) {
                    return false;
                }
                if is_number_parser(call) {
                    return was_direct && !is_rendered_as_text(outward);
                }
                return is_static_call(call, "console", None) || is_dom_presentation_setter(call);
            }
            AstKind::AssignmentExpression(assign) => {
                return assign.right.span() == child && is_style_target(&assign.left);
            }
            AstKind::JSXAttribute(attr) => {
                let JSXAttributeName::Identifier(name) = &attr.name else {
                    return true;
                };
                let name = name.name.as_str();
                return GEOMETRY_ATTRIBUTES.contains(&name)
                    || (!HUMAN_READABLE_ATTRIBUTES.contains(&name)
                        && matches!(
                            outward.next(),
                            Some((AstKind::JSXOpeningElement(opening), _))
                                if matches!(opening.name, JSXElementName::Identifier(_))
                        ));
            }
            _ => return false,
        }
    }
    false
}

/// `true` if a rounded number goes straight back into text: `${Number(n.toFixed(1))}%` or a JSX
/// child. It is then displayed without localization, just like the `toFixed()` string.
fn is_rendered_as_text(mut outward: Outward<'_, '_>) -> bool {
    while let Some((kind, child)) = outward.next() {
        match kind {
            AstKind::ConditionalExpression(cond) if cond.test.span() != child => {}
            AstKind::LogicalExpression(_) => {}
            AstKind::TemplateLiteral(template) => {
                return !is_css_or_svg_placeholder(template, child);
            }
            AstKind::JSXExpressionContainer(_) => {
                return matches!(
                    outward.next(),
                    Some((AstKind::JSXElement(_) | AstKind::JSXFragment(_), _))
                );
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

/// `element.setAttribute('x', ...)` and `style.setProperty('--x', ...)`, except for attributes
/// that people read.
fn is_dom_presentation_setter(call: &CallExpression<'_>) -> bool {
    let name_index = match callee_name(call) {
        Some("setAttribute" | "setProperty") => 0,
        Some("setAttributeNS") => 1,
        _ => return false,
    };
    !matches!(
        call.arguments.get(name_index),
        Some(Argument::StringLiteral(name))
            if HUMAN_READABLE_ATTRIBUTES.iter().any(|attr| name.value == *attr)
    )
}

/// `element.style.opacity = ...`, `element.style[name] = ...`, and canvas paint properties.
fn is_style_target(target: &AssignmentTarget<'_>) -> bool {
    let object = match target {
        AssignmentTarget::StaticMemberExpression(member) => {
            if matches!(
                member.property.name.as_str(),
                "cssText" | "fillStyle" | "shadowColor" | "strokeStyle"
            ) {
                return true;
            }
            &member.object
        }
        AssignmentTarget::ComputedMemberExpression(member) => &member.object,
        _ => return false,
    };
    match object.get_inner_expression() {
        Expression::StaticMemberExpression(member) => member.property.name == "style",
        Expression::Identifier(id) => id.name == "style",
        _ => false,
    }
}

fn is_css_or_svg_placeholder(template: &TemplateLiteral<'_>, expression: Span) -> bool {
    let Some(index) = template
        .expressions
        .iter()
        .position(|expr| expr.span() == expression)
    else {
        return false;
    };
    let after = template.quasis[index + 1].value.raw.as_str();
    if starts_with_css_unit(after) {
        return true;
    }
    let before: Vec<&str> = template.quasis[..=index]
        .iter()
        .map(|quasi| quasi.value.raw.as_str())
        .collect();
    is_inside_css_function(&before.join("0")) || is_svg_geometry(template)
}

fn starts_with_css_unit(text: &str) -> bool {
    let end = text
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(text.len());
    CSS_UNITS.contains(&&text[..end])
}

fn is_inside_css_function(before: &str) -> bool {
    let mut depth = 0usize;
    for (index, ch) in before.char_indices().rev() {
        match ch {
            ')' => depth += 1,
            '(' if depth > 0 => depth -= 1,
            '(' => {
                let head = &before[..index];
                let start = head
                    .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                    .map_or(0, |i| i + 1);
                if CSS_FUNCTIONS.contains(&&head[start..]) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

fn is_path_command(c: char) -> bool {
    "MLHVCSQTAZmlhvcsqtaz".contains(c)
}

/// `true` for a path command picked by a condition: `index === 0 ? 'M' : 'L'`.
fn is_conditional_path_command(expr: &Expression<'_>) -> bool {
    let is_command = |expr: &Expression<'_>| {
        matches!(
            expr.get_inner_expression(),
            Expression::StringLiteral(text)
                if text.value.as_str().is_some_and(|text| {
                    text.len() == 1 && text.chars().all(is_path_command)
                })
        )
    };
    matches!(
        expr.get_inner_expression(),
        Expression::ConditionalExpression(cond)
            if is_command(&cond.consequent) && is_command(&cond.alternate)
    )
}

/// `true` for templates made only of SVG path commands and coordinates (`M${x} ${y}`),
/// comma-separated coordinate pairs without spaces (`${x},${y}`), or CSS percentage pairs
/// (`${x}% ${y}%`).
fn is_svg_geometry(template: &TemplateLiteral<'_>) -> bool {
    if is_percentage_pair(template) {
        return true;
    }
    let mut has_command = template.expressions.iter().any(is_conditional_path_command);
    let last = template.quasis.len() - 1;
    for (index, quasi) in template.quasis.iter().enumerate() {
        let text = quasi.value.raw.as_str();
        if !text.chars().all(|c| {
            is_path_command(c) || c.is_ascii_digit() || c.is_ascii_whitespace() || ",.-".contains(c)
        }) {
            return false;
        }
        // A command must introduce a coordinate; this excludes unit suffixes like `${n}s`.
        if index < last {
            let mut tail = text.trim_end().chars().rev();
            has_command |= tail.next().is_some_and(is_path_command)
                && tail
                    .next()
                    .is_none_or(|c| c.is_ascii_whitespace() || c == ',');
        }
    }
    has_command
        || (template.expressions.len() == 2
            && template.quasis[0].value.raw.is_empty()
            && template.quasis[1].value.raw == ","
            && template.quasis[2].value.raw.is_empty())
}

fn is_percentage_pair(template: &TemplateLiteral<'_>) -> bool {
    let text: Vec<&str> = template
        .quasis
        .iter()
        .map(|quasi| quasi.value.raw.as_str())
        .collect();
    text == ["", "% ", "%"]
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
